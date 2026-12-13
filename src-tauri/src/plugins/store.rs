//! Loja de plugins oficiais (ADR 0015). O catálogo (`catalog.json`) e os zips
//! são publicados nas releases do GitHub e assinados com a mesma chave
//! minisign do updater. Nada é guardado em memória nem consultado em
//! background: cada chamada baixa, confere a assinatura e descarta.

use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State, WebviewWindow};

use super::{
    commands::{self, Permission, PluginInfo},
    plugins_dir, version_at_least, Origin, OFFICIAL_PREFIX,
};
use crate::core::registry::Registry;

const CATALOG_URL: &str =
    "https://github.com/Pscodium/ocs-tools/releases/latest/download/catalog.json";
const MAX_CATALOG: usize = 1024 * 1024;
const MAX_PACKAGE: usize = 20 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub schema: u32,
    pub plugins: Vec<Entry>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub min_app_version: Option<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
    /// Títulos dos comandos (só para exibir).
    #[serde(default)]
    pub commands: Vec<String>,
    pub url: String,
    pub size: u64,
    /// Conteúdo do `.sig` do zip (`tauri signer sign`), em base64.
    pub signature: String,
}

/// Item como a tela mostra: catálogo + estado local.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreItem {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub commands: Vec<String>,
    pub permissions: Vec<Permission>,
    pub size: u64,
    /// Versão instalada, se houver.
    pub installed: Option<String>,
    /// `false` quando pede um app mais novo.
    pub compatible: bool,
    pub min_app_version: Option<String>,
}

/// Confere a assinatura minisign (formato do `tauri signer`: tudo em base64).
pub fn verify(data: &[u8], signature_b64: &str, pubkey_b64: &str) -> Result<(), String> {
    let decode = |s: &str| -> Result<String, String> {
        let raw = base64::engine::general_purpose::STANDARD
            .decode(s.trim())
            .map_err(|e| e.to_string())?;
        String::from_utf8(raw).map_err(|e| e.to_string())
    };
    let key = minisign_verify::PublicKey::decode(&decode(pubkey_b64)?)
        .map_err(|e| format!("chave pública inválida: {e}"))?;
    let sig = minisign_verify::Signature::decode(&decode(signature_b64)?)
        .map_err(|e| format!("assinatura inválida: {e}"))?;
    key.verify(data, &sig, true)
        .map_err(|_| "assinatura não confere".to_string())
}

pub fn parse_catalog(raw: &[u8]) -> Result<Catalog, String> {
    let catalog: Catalog =
        serde_json::from_slice(raw).map_err(|e| format!("catálogo inválido: {e}"))?;
    if catalog.schema != 1 {
        return Err(format!(
            "catálogo na versão {}; atualize o OCS Tools",
            catalog.schema
        ));
    }
    if let Some(bad) = catalog
        .plugins
        .iter()
        .find(|e| !e.id.starts_with(OFFICIAL_PREFIX) || !e.url.starts_with("https://"))
    {
        return Err(format!("entrada inválida no catálogo: {}", bad.id));
    }
    Ok(catalog)
}

fn pubkey(app: &AppHandle) -> Result<String, String> {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey"))
        .and_then(|k| k.as_str())
        .map(str::to_owned)
        .ok_or_else(|| "chave pública ausente na configuração".into())
}

async fn download(url: &str, max: usize) -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .user_agent("ocs-tools")
        .timeout(TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("sem conexão com a loja: {e}"))?;
    if resp.content_length().is_some_and(|n| n as usize > max) {
        return Err("arquivo grande demais".into());
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
    if bytes.len() > max {
        return Err("arquivo grande demais".into());
    }
    Ok(bytes.to_vec())
}

/// Só no build de e2e: `OCS_STORE_DIR` aponta para uma pasta com o catálogo
/// e os zips (gerada por `scripts/build-plugins.mjs`), sem assinatura.
#[cfg(feature = "e2e")]
fn local_store() -> Option<std::path::PathBuf> {
    std::env::var_os("OCS_STORE_DIR").map(Into::into)
}

async fn fetch_catalog(app: &AppHandle) -> Result<Catalog, String> {
    #[cfg(feature = "e2e")]
    if let Some(dir) = local_store() {
        let raw = std::fs::read(dir.join("catalog.json")).map_err(|e| e.to_string())?;
        return parse_catalog(&raw);
    }
    let raw = download(CATALOG_URL, MAX_CATALOG).await?;
    let sig = download(&format!("{CATALOG_URL}.sig"), 4096).await?;
    verify(&raw, &String::from_utf8_lossy(&sig), &pubkey(app)?)?;
    parse_catalog(&raw)
}

async fn fetch_package(app: &AppHandle, entry: &Entry) -> Result<Vec<u8>, String> {
    #[cfg(feature = "e2e")]
    if let Some(dir) = local_store() {
        let name = entry.url.rsplit('/').next().unwrap_or_default();
        return std::fs::read(dir.join(name)).map_err(|e| e.to_string());
    }
    let bytes = download(&entry.url, MAX_PACKAGE).await?;
    if bytes.len() as u64 != entry.size {
        return Err("tamanho do pacote não bate com o catálogo".into());
    }
    verify(&bytes, &entry.signature, &pubkey(app)?)?;
    Ok(bytes)
}

#[tauri::command]
pub async fn store_catalog(
    app: AppHandle,
    window: WebviewWindow,
    registry: State<'_, Registry>,
) -> Result<Vec<StoreItem>, String> {
    commands::ensure_plugins_window(&window)?;
    let catalog = fetch_catalog(&app).await?;
    let app_version = app.package_info().version.to_string();
    Ok(catalog
        .plugins
        .into_iter()
        .map(|e| StoreItem {
            installed: registry.tool(&e.id).map(|t| t.manifest.version),
            compatible: e
                .min_app_version
                .as_deref()
                .is_none_or(|min| version_at_least(&app_version, min)),
            permissions: e
                .permissions
                .iter()
                .map(|p| Permission {
                    id: p.clone(),
                    label: commands::permission_label(p),
                })
                .collect(),
            id: e.id,
            name: e.name,
            version: e.version,
            description: e.description,
            commands: e.commands,
            size: e.size,
            min_app_version: e.min_app_version,
        })
        .collect())
}

/// Baixa, confere a assinatura e instala (com o diálogo de permissões).
#[tauri::command]
pub async fn store_install(
    app: AppHandle,
    window: WebviewWindow,
    id: String,
) -> Result<Option<PluginInfo>, String> {
    commands::ensure_plugins_window(&window)?;
    let catalog = fetch_catalog(&app).await?;
    let entry = catalog
        .plugins
        .iter()
        .find(|e| e.id == id)
        .ok_or("plugin não está no catálogo")?;
    let bytes = fetch_package(&app, entry).await?;

    let dir = plugins_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let zip = dir.join(format!(".download-{id}.zip"));
    std::fs::write(&zip, bytes).map_err(|e| e.to_string())?;
    // Loja local do e2e: sem diálogo nativo (não automatizável).
    #[cfg(feature = "e2e")]
    let confirm = local_store().is_none();
    #[cfg(not(feature = "e2e"))]
    let confirm = true;
    let result = commands::do_install(&app, &window, &zip, Origin::Store, confirm, Some(entry));
    let _ = std::fs::remove_file(&zip);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    // Par gerado com `tauri signer generate` só para o teste (sem senha).
    const TEST_PUBKEY: &str = include_str!("../../tests/fixtures/store/test.key.pub");
    const TEST_SIG: &str = include_str!("../../tests/fixtures/store/payload.txt.sig");
    const PAYLOAD: &[u8] = include_bytes!("../../tests/fixtures/store/payload.txt");

    #[test]
    fn verifies_tauri_signer_signatures() {
        assert!(verify(PAYLOAD, TEST_SIG, TEST_PUBKEY).is_ok());
        let mut tampered = PAYLOAD.to_vec();
        tampered.push(b'!');
        assert!(verify(&tampered, TEST_SIG, TEST_PUBKEY).is_err());
    }

    fn entry(id: &str, url: &str) -> String {
        format!(
            r#"{{"id":"{id}","name":"X","version":"1.0.0","url":"{url}","size":1,"signature":"s"}}"#
        )
    }

    #[test]
    fn catalog_accepts_only_official_https_entries() {
        let ok = format!(
            r#"{{"schema":1,"plugins":[{}]}}"#,
            entry("ocs.plugin.json", "https://x/a.zip")
        );
        assert_eq!(parse_catalog(ok.as_bytes()).unwrap().plugins.len(), 1);
        let foreign = format!(
            r#"{{"schema":1,"plugins":[{}]}}"#,
            entry("dev.x.y", "https://x/a.zip")
        );
        assert!(parse_catalog(foreign.as_bytes()).is_err());
        let http = format!(
            r#"{{"schema":1,"plugins":[{}]}}"#,
            entry("ocs.plugin.json", "http://x/a.zip")
        );
        assert!(parse_catalog(http.as_bytes()).is_err());
        assert!(parse_catalog(br#"{"schema":2,"plugins":[]}"#).is_err());
    }
}
