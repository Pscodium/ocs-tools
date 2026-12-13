//! Comandos da janela "Plugins" (ferramenta nativa `dev.ocs.plugins`).
//! Instalar sempre mostra as permissões num diálogo nativo antes de copiar.

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use super::{install, plugins_dir, scan, stage, store, uninstall, Origin, Staged, OFFICIAL_PREFIX};
use crate::{
    api,
    core::{
        hotkeys,
        registry::{Manifest, Registry, Source},
        windows,
    },
};

const TOOL_ID: &str = "dev.ocs.plugins";

pub(super) fn ensure_plugins_window(window: &WebviewWindow) -> Result<(), String> {
    if api::owner(window)?.manifest.id == TOOL_ID {
        Ok(())
    } else {
        Err("comando restrito à janela de plugins".into())
    }
}

/// Texto mostrado ao usuário para cada permissão.
pub fn permission_label(p: &str) -> &'static str {
    match p {
        "clipboard:read" => "Ler a área de transferência",
        "clipboard:write" => "Escrever na área de transferência",
        "notification" => "Mostrar notificações",
        "screen:capture" => "Capturar a tela",
        "fs:read" => "Ler arquivos escolhidos por você",
        "fs:write" => "Gravar arquivos escolhidos por você",
        "shell:open" => "Abrir links no navegador",
        "process:list" => "Listar processos",
        "process:kill" => "Encerrar processos",
        "net:local-server" => "Abrir um servidor na rede local",
        "storage" => "Guardar dados próprios",
        "window" => "Redimensionar e mover a própria janela",
        _ => "Permissão desconhecida",
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Permission {
    pub id: String,
    pub label: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub commands: Vec<String>,
    pub permissions: Vec<Permission>,
    /// Instalado pela loja (prefixo oficial).
    pub official: bool,
}

impl From<&Manifest> for PluginInfo {
    fn from(m: &Manifest) -> Self {
        Self {
            id: m.id.clone(),
            name: m.name.clone(),
            version: m.version.clone(),
            description: m.description.clone(),
            commands: m.commands.iter().map(|c| c.title.clone()).collect(),
            official: m.id.starts_with(OFFICIAL_PREFIX),
            permissions: m
                .permissions
                .iter()
                .map(|p| Permission {
                    id: p.clone(),
                    label: permission_label(p),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginList {
    pub plugins: Vec<PluginInfo>,
    /// Ferramentas embutidas no binário (só exibição).
    pub builtins: Vec<PluginInfo>,
    /// Pastas em `plugins/` que não carregaram, com o motivo.
    pub errors: Vec<String>,
    pub dir: String,
}

fn app_version(app: &AppHandle) -> String {
    app.package_info().version.to_string()
}

/// Fecha todas as janelas do plugin (antes de atualizar ou remover).
fn close_windows(app: &AppHandle, tool_id: &str) {
    for (label, window) in app.webview_windows() {
        if windows::tool_id_from_label(&label).as_deref() == Some(tool_id) {
            let _ = window.close();
        }
    }
}

fn confirm_text(staged: &Staged, current: Option<&str>) -> String {
    let m = &staged.manifest;
    let action = match current {
        Some(v) => format!("Atualizar \"{}\" de {v} para {}?", m.name, m.version),
        None => format!("Instalar \"{}\" {}?", m.name, m.version),
    };
    let perms = if m.permissions.is_empty() {
        "• Nenhuma".to_string()
    } else {
        m.permissions
            .iter()
            .map(|p| format!("• {}", permission_label(p)))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let commands = m
        .commands
        .iter()
        .map(|c| format!("• {}", c.title))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "{action}\n\n{}\n\nO plugin poderá:\n{perms}\n\nComandos na paleta:\n{commands}\n\nId: {}",
        m.description, m.id
    )
}

/// Copia, registra e liga os atalhos. `confirm = false` só no e2e.
/// `expected`: entrada do catálogo que o pacote precisa bater (loja).
pub(super) fn do_install(
    app: &AppHandle,
    window: &WebviewWindow,
    source: &Path,
    origin: Origin,
    confirm: bool,
    expected: Option<&store::Entry>,
) -> Result<Option<PluginInfo>, String> {
    let dir = plugins_dir(app)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let staged = stage(source, &dir, &app_version(app), origin)?;
    if let Some(e) = expected {
        if staged.manifest.id != e.id || staged.manifest.version != e.version {
            return Err("o pacote não bate com o catálogo".into());
        }
    }
    let registry = app.state::<Registry>();
    let current = registry.tool(&staged.manifest.id);
    if matches!(current.as_ref().map(|t| &t.source), Some(Source::Builtin)) {
        return Err(format!("'{}' é uma ferramenta nativa", staged.manifest.id));
    }
    if confirm {
        let ok = app
            .dialog()
            .message(confirm_text(
                &staged,
                current.as_ref().map(|t| t.manifest.version.as_str()),
            ))
            .title("Instalar plugin")
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancelCustom(
                "Instalar".into(),
                "Cancelar".into(),
            ))
            .parent(window)
            .blocking_show();
        if !ok {
            return Ok(None);
        }
    }
    let id = staged.manifest.id.clone();
    close_windows(app, &id);
    hotkeys::unregister_tool(app, &id);
    let target = install(&staged, &dir)?;
    registry
        .upsert_plugin(staged.manifest.clone(), target)
        .map_err(|e| e.to_string())?;
    hotkeys::register_tool_defaults(app, &id);
    Ok(Some(PluginInfo::from(&staged.manifest)))
}

#[tauri::command]
pub async fn plugins_list(
    app: AppHandle,
    window: WebviewWindow,
    registry: State<'_, Registry>,
) -> Result<PluginList, String> {
    ensure_plugins_window(&window)?;
    let dir = plugins_dir(&app)?;
    let (_, errors) = scan(&dir, &app_version(&app));
    Ok(PluginList {
        plugins: registry
            .plugins()
            .iter()
            .map(|t| PluginInfo::from(&t.manifest))
            .collect(),
        builtins: registry
            .builtins()
            .iter()
            .map(|t| PluginInfo::from(&t.manifest))
            .collect(),
        errors,
        dir: dir.display().to_string(),
    })
}

/// `kind`: `"folder"` (pasta com manifest.json) ou `"zip"` (.zip/.ocsplugin).
#[tauri::command]
pub async fn plugins_install(
    app: AppHandle,
    window: WebviewWindow,
    kind: String,
) -> Result<Option<PluginInfo>, String> {
    ensure_plugins_window(&window)?;
    let picker = app.dialog().file().set_parent(&window);
    let picked = if kind == "folder" {
        picker
            .set_title("Escolher a pasta do plugin")
            .blocking_pick_folder()
    } else {
        picker
            .set_title("Escolher o pacote do plugin")
            .add_filter("Plugin", &["zip", "ocsplugin"])
            .blocking_pick_file()
    };
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    do_install(&app, &window, &path, Origin::Local, true, None)
}

#[tauri::command]
pub async fn plugins_uninstall(
    app: AppHandle,
    window: WebviewWindow,
    registry: State<'_, Registry>,
    id: String,
) -> Result<(), String> {
    ensure_plugins_window(&window)?;
    if registry.tool(&id).is_none_or(|t| !t.is_plugin()) {
        return Err("plugin não encontrado".into());
    }
    close_windows(&app, &id);
    hotkeys::unregister_tool(&app, &id);
    registry.remove_plugin(&id);
    uninstall(&plugins_dir(&app)?, &id)?;
    // Dados guardados pelo plugin (`storage`) vão junto.
    if let Ok(data) = app.path().app_data_dir() {
        let _ = std::fs::remove_file(data.join("storage").join(format!("{id}.json")));
    }
    Ok(())
}

#[tauri::command]
pub async fn plugins_open_folder(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    ensure_plugins_window(&window)?;
    let dir = plugins_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    crate::platform::reveal_in_file_manager(&dir).map_err(|e| e.to_string())
}

/// Só no build de e2e (`--features e2e`): instala de um caminho, sem diálogos.
#[tauri::command]
pub async fn plugins_install_path(
    app: AppHandle,
    window: WebviewWindow,
    path: String,
) -> Result<Option<PluginInfo>, String> {
    ensure_plugins_window(&window)?;
    #[cfg(feature = "e2e")]
    return do_install(
        &app,
        &window,
        &PathBuf::from(path),
        Origin::Local,
        false,
        None,
    );
    #[cfg(not(feature = "e2e"))]
    {
        let _ = (app, path, PathBuf::new());
        Err("comando disponível só no build de testes".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::registry::KNOWN_PERMISSIONS;

    #[test]
    fn every_known_permission_has_a_label() {
        for p in KNOWN_PERMISSIONS {
            assert_ne!(permission_label(p), "Permissão desconhecida", "{p}");
        }
    }
}
