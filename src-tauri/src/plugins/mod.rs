//! Plugins: pastas em `<app_data>/plugins/<id>/` com `manifest.json` +
//! `index.html` já buildado. Usam o mesmo manifest/registry/Core API das
//! nativas (ADR 0003) e rodam numa origem própria (`plugin://`), sem backend
//! Rust e sem processo residente (ADR 0012).

pub mod commands;
pub mod protocol;
pub mod store;

use std::{
    fs,
    io::{self, Read},
    path::{Component, Path, PathBuf},
};

use tauri::{AppHandle, Manager};

use crate::core::registry::{Manifest, Mode, Registry};

/// Prefixo reservado às ferramentas nativas.
const RESERVED_PREFIX: &str = "dev.ocs.";
/// Prefixo dos plugins oficiais: só entra pela loja (catálogo assinado, ADR 0015).
pub const OFFICIAL_PREFIX: &str = "ocs.plugin.";
const MANIFEST: &str = "manifest.json";
const ENTRY: &str = "index.html";
/// Limite por arquivo extraído de um zip (anti zip-bomb).
const MAX_ZIP_ENTRY: u64 = 50 * 1024 * 1024;

pub fn plugins_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("plugins"))
}

/// `"0.3.0" <= "0.6.0"`. Partes ausentes valem 0; sufixos (`-beta`) são ignorados.
pub fn version_at_least(current: &str, minimum: &str) -> bool {
    fn parts(v: &str) -> [u64; 3] {
        let core = v.split(['-', '+']).next().unwrap_or_default();
        let mut out = [0; 3];
        for (i, p) in core.split('.').take(3).enumerate() {
            out[i] = p.trim().parse().unwrap_or(0);
        }
        out
    }
    parts(current) >= parts(minimum)
}

/// De onde vem o plugin: decide se o prefixo oficial é aceito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Pasta ou zip escolhido pelo usuário (externo).
    Local,
    /// Baixado da loja, com assinatura conferida.
    Store,
    /// Já instalado (scan no start).
    Installed,
}

/// Regras de plugin além das do manifest.
pub fn validate(
    manifest: &Manifest,
    dir: &Path,
    app_version: &str,
    origin: Origin,
) -> Result<(), String> {
    manifest.validate().map_err(|e| e.to_string())?;
    if manifest.id.starts_with(RESERVED_PREFIX) {
        return Err(format!(
            "o id '{}' usa o prefixo reservado '{RESERVED_PREFIX}'",
            manifest.id
        ));
    }
    let official = manifest.id.starts_with(OFFICIAL_PREFIX);
    if official && origin == Origin::Local {
        return Err(format!(
            "o prefixo '{OFFICIAL_PREFIX}' é dos plugins oficiais; instale pela loja"
        ));
    }
    if !official && origin == Origin::Store {
        return Err("plugin da loja sem o prefixo oficial".into());
    }
    if let Some(min) = &manifest.min_app_version {
        if !version_at_least(app_version, min) {
            return Err(format!(
                "precisa do OCS Tools {min} ou mais novo (este é {app_version})"
            ));
        }
    }
    if !dir.join(ENTRY).is_file() {
        return Err(format!("falta o '{ENTRY}' na pasta do plugin"));
    }
    if manifest.commands.iter().any(|c| c.mode == Mode::Overlay)
        && !manifest.permissions.iter().any(|p| p == "screen:capture")
    {
        return Err("comando 'overlay' exige a permissão 'screen:capture'".into());
    }
    Ok(())
}

pub fn read_manifest(dir: &Path) -> Result<Manifest, String> {
    let raw = fs::read_to_string(dir.join(MANIFEST))
        .map_err(|e| format!("não foi possível ler {MANIFEST}: {e}"))?;
    Manifest::parse(&raw).map_err(|e| e.to_string())
}

/// Lê todos os plugins instalados. Plugin inválido é pulado (com motivo), não derruba o app.
pub fn scan(dir: &Path, app_version: &str) -> (Vec<(Manifest, PathBuf)>, Vec<String>) {
    let mut ok = Vec::new();
    let mut errors = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return (ok, errors);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !path.is_dir() || name.starts_with('.') {
            continue;
        }
        match read_manifest(&path)
            .and_then(|m| validate(&m, &path, app_version, Origin::Installed).map(|_| m))
        {
            Ok(m) if m.id == name => ok.push((m, path)),
            Ok(m) => errors.push(format!("{name}: pasta não bate com o id '{}'", m.id)),
            Err(e) => errors.push(format!("{name}: {e}")),
        }
    }
    (ok, errors)
}

/// Carrega os plugins no registry. Chamado no start (antes dos atalhos).
pub fn load_into(app: &AppHandle, registry: &Registry) {
    let Ok(dir) = plugins_dir(app) else { return };
    let (plugins, errors) = scan(&dir, &app.package_info().version.to_string());
    for err in errors {
        eprintln!("plugin ignorado: {err}");
    }
    for (manifest, path) in plugins {
        if let Err(err) = registry.upsert_plugin(manifest, path) {
            eprintln!("plugin ignorado: {err}");
        }
    }
}

/// Caminho de um arquivo pedido pela webview, garantidamente dentro da pasta.
pub fn resolve_asset(dir: &Path, request_path: &str) -> Option<PathBuf> {
    let rel = Path::new(request_path.trim_start_matches('/'));
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let base = dir.canonicalize().ok()?;
    let full = base.join(rel).canonicalize().ok()?;
    (full.starts_with(&base) && full.is_file()).then_some(full)
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
        // links simbólicos são ignorados de propósito
    }
    Ok(())
}

/// Extrai um zip numa pasta (sem sair dela) e devolve a pasta do plugin:
/// a raiz, ou a única subpasta se o `manifest.json` estiver dentro dela.
fn extract_zip(zip_path: &Path, to: &Path) -> Result<PathBuf, String> {
    let file = fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("zip inválido: {e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
        // `enclosed_name` recusa caminhos absolutos e `..` (zip slip).
        let Some(rel) = entry.enclosed_name() else {
            return Err(format!("caminho inseguro no zip: {}", name));
        };
        let out = to.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if entry.size() > MAX_ZIP_ENTRY {
            return Err(format!("arquivo grande demais no zip: {}", name));
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut buf = Vec::with_capacity(entry.size() as usize);
        (&mut entry)
            .take(MAX_ZIP_ENTRY + 1)
            .read_to_end(&mut buf)
            .map_err(|e| e.to_string())?;
        if buf.len() as u64 > MAX_ZIP_ENTRY {
            return Err(format!("arquivo grande demais no zip: {}", name));
        }
        fs::write(&out, buf).map_err(|e| e.to_string())?;
    }
    if to.join(MANIFEST).is_file() {
        return Ok(to.to_path_buf());
    }
    let subdirs: Vec<PathBuf> = fs::read_dir(to)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    match subdirs.as_slice() {
        [only] if only.join(MANIFEST).is_file() => Ok(only.clone()),
        _ => Err(format!("o zip não tem um '{MANIFEST}' na raiz")),
    }
}

/// Plugin pronto para instalar: já extraído/validado numa pasta temporária.
pub struct Staged {
    pub manifest: Manifest,
    source_dir: PathBuf,
    temp: Option<PathBuf>,
}

impl Drop for Staged {
    fn drop(&mut self) {
        if let Some(temp) = &self.temp {
            let _ = fs::remove_dir_all(temp);
        }
    }
}

/// Lê e valida um plugin (pasta ou `.zip`/`.ocsplugin`) sem instalar nada.
pub fn stage(
    source: &Path,
    plugins: &Path,
    app_version: &str,
    origin: Origin,
) -> Result<Staged, String> {
    let (source_dir, temp) = if source.is_dir() {
        (source.to_path_buf(), None)
    } else {
        let token: String = crate::platform::random_bytes::<6>()
            .map_err(|e| e.to_string())?
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let temp = plugins.join(format!(".staging-{token}"));
        fs::create_dir_all(&temp).map_err(|e| e.to_string())?;
        match extract_zip(source, &temp) {
            Ok(dir) => (dir, Some(temp)),
            Err(e) => {
                let _ = fs::remove_dir_all(&temp);
                return Err(e);
            }
        }
    };
    let staged = Staged {
        manifest: read_manifest(&source_dir)?,
        source_dir,
        temp,
    };
    validate(&staged.manifest, &staged.source_dir, app_version, origin)?;
    Ok(staged)
}

/// Copia para `<plugins>/<id>` (substitui a versão anterior). Devolve a pasta final.
pub fn install(staged: &Staged, plugins: &Path) -> Result<PathBuf, String> {
    let target = plugins.join(&staged.manifest.id);
    let fresh = plugins.join(format!(".new-{}", staged.manifest.id));
    let _ = fs::remove_dir_all(&fresh);
    copy_dir(&staged.source_dir, &fresh).map_err(|e| format!("falha ao copiar: {e}"))?;
    if target.exists() {
        fs::remove_dir_all(&target)
            .map_err(|e| format!("falha ao remover versão anterior: {e}"))?;
    }
    fs::rename(&fresh, &target).map_err(|e| format!("falha ao instalar: {e}"))?;
    Ok(target)
}

/// Apaga a pasta do plugin. Só dentro de `plugins` e só com id válido.
pub fn uninstall(plugins: &Path, tool_id: &str) -> Result<(), String> {
    if tool_id.starts_with(RESERVED_PREFIX)
        || tool_id.is_empty()
        || !tool_id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.')
    {
        return Err("id de plugin inválido".into());
    }
    let dir = plugins.join(tool_id);
    if dir.is_dir() {
        fs::remove_dir_all(&dir).map_err(|e| format!("falha ao remover: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_dir(name: &str) -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ocs-plugins-{}-{name}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn manifest_json(id: &str) -> String {
        format!(
            r#"{{ "id": "{id}", "name": "Teste", "version": "1.0.0", "minAppVersion": "0.1.0",
                "commands": [{{ "id": "open", "title": "Abrir", "mode": "view", "window": {{ "width": 300, "height": 200 }} }}],
                "permissions": ["storage"] }}"#
        )
    }

    fn write_plugin(dir: &Path, id: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join(MANIFEST), manifest_json(id)).unwrap();
        fs::write(dir.join(ENTRY), "<h1>oi</h1>").unwrap();
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(version_at_least("0.10.0", "0.9.5"));
        assert!(version_at_least("1.0.0", "1"));
        assert!(version_at_least("0.7.0-beta", "0.7.0"));
        assert!(!version_at_least("0.6.0", "0.7.0"));
    }

    #[test]
    fn scan_keeps_valid_and_reports_invalid() {
        let root = temp_dir("scan");
        write_plugin(&root.join("dev.teste.ok"), "dev.teste.ok");
        write_plugin(&root.join("dev.ocs.fake"), "dev.ocs.fake");
        write_plugin(&root.join("outro-nome"), "dev.teste.nome");
        fs::create_dir_all(root.join("sem-manifest")).unwrap();
        fs::create_dir_all(root.join(".staging-x")).unwrap();

        let (ok, errors) = scan(&root, "0.7.0");
        assert_eq!(ok.len(), 1);
        assert_eq!(ok[0].0.id, "dev.teste.ok");
        assert_eq!(errors.len(), 3, "{errors:?}");
        assert!(errors.iter().any(|e| e.contains("reservado")));
    }

    #[test]
    fn official_prefix_only_from_the_store() {
        let root = temp_dir("official");
        let off = root.join("o");
        write_plugin(&off, "ocs.plugin.json");
        let m = read_manifest(&off).unwrap();
        assert!(validate(&m, &off, "1.0.0", Origin::Local)
            .unwrap_err()
            .contains("loja"));
        assert!(validate(&m, &off, "1.0.0", Origin::Store).is_ok());
        assert!(validate(&m, &off, "1.0.0", Origin::Installed).is_ok());
        let ext = root.join("e");
        write_plugin(&ext, "dev.teste.ext");
        let m = read_manifest(&ext).unwrap();
        assert!(validate(&m, &ext, "1.0.0", Origin::Store).is_err());
        assert!(validate(&m, &ext, "1.0.0", Origin::Local).is_ok());
    }

    #[test]
    fn rejects_missing_entry_and_newer_min_version() {
        let root = temp_dir("rules");
        let dir = root.join("p");
        write_plugin(&dir, "dev.teste.p");
        let m = read_manifest(&dir).unwrap();
        assert!(validate(&m, &dir, "0.0.1", Origin::Local)
            .unwrap_err()
            .contains("0.1.0"));
        fs::remove_file(dir.join(ENTRY)).unwrap();
        assert!(validate(&m, &dir, "1.0.0", Origin::Local)
            .unwrap_err()
            .contains(ENTRY));
    }

    #[test]
    fn assets_cannot_escape_the_plugin_folder() {
        let root = temp_dir("assets");
        let dir = root.join("p");
        write_plugin(&dir, "dev.teste.p");
        fs::write(root.join("segredo.txt"), "x").unwrap();
        assert!(resolve_asset(&dir, "/index.html").is_some());
        assert!(resolve_asset(&dir, "../segredo.txt").is_none());
        assert!(resolve_asset(&dir, "/../segredo.txt").is_none());
        assert!(resolve_asset(&dir, "C:/Windows/win.ini").is_none());
        assert!(resolve_asset(&dir, "nao-existe.js").is_none());
    }

    fn make_zip(path: &Path, entries: &[(&str, &str)]) {
        let file = fs::File::create(path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, body) in entries {
            zip.start_file(*name, opts).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn installs_from_folder_and_zip_with_top_folder_then_uninstalls() {
        let root = temp_dir("install");
        let plugins = root.join("plugins");
        fs::create_dir_all(&plugins).unwrap();

        let src = root.join("src");
        write_plugin(&src, "dev.teste.pasta");
        let staged = stage(&src, &plugins, "0.7.0", Origin::Local).unwrap();
        let dir = install(&staged, &plugins).unwrap();
        assert!(dir.join(ENTRY).is_file());

        let zip_path = root.join("p.ocsplugin");
        let manifest = manifest_json("dev.teste.zip");
        make_zip(
            &zip_path,
            &[
                ("meu-plugin/manifest.json", &manifest),
                ("meu-plugin/index.html", "<p>zip</p>"),
            ],
        );
        let staged = stage(&zip_path, &plugins, "0.7.0", Origin::Local).unwrap();
        let dir = install(&staged, &plugins).unwrap();
        drop(staged);
        assert_eq!(fs::read_to_string(dir.join(ENTRY)).unwrap(), "<p>zip</p>");
        // a pasta temporária some
        assert!(!fs::read_dir(&plugins)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with('.')));

        uninstall(&plugins, "dev.teste.zip").unwrap();
        assert!(!dir.exists());
        assert!(uninstall(&plugins, "../x").is_err());
        assert!(uninstall(&plugins, "dev.ocs.ports").is_err());
    }

    #[test]
    fn zip_slip_is_refused() {
        let root = temp_dir("slip");
        let zip_path = root.join("mal.zip");
        make_zip(&zip_path, &[("../fora.txt", "x"), ("manifest.json", "{}")]);
        let err = stage(&zip_path, &root, "0.7.0", Origin::Local)
            .err()
            .unwrap();
        assert!(err.contains("inseguro"), "{err}");
        assert!(!root.parent().unwrap().join("fora.txt").exists());
    }
}
