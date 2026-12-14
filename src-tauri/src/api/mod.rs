//! Core API exposta às ferramentas. Toda chamada passa por `require`: a janela
//! que chamou precisa pertencer a uma ferramenta cujo manifest declara a permissão.
//! É a mesma checagem que os plugins (etapa 7) vão usar.

pub mod clipboard;
pub mod fs;
pub mod qr;
pub mod screen;
pub mod shell;
pub mod storage;
pub mod window;

use tauri::{Manager, WebviewWindow};

use crate::core::{
    registry::{Manifest, Registry, Tool},
    windows,
};

/// Ferramenta dona da janela (nativa ou plugin).
pub fn owner(window: &WebviewWindow) -> Result<Tool, String> {
    let tool_id = windows::tool_id_from_label(window.label()).ok_or_else(|| {
        format!(
            "a janela '{}' não pertence a uma ferramenta",
            window.label()
        )
    })?;
    window
        .state::<Registry>()
        .tool(&tool_id)
        .ok_or_else(|| format!("ferramenta '{tool_id}' não registrada"))
}

/// Devolve o id da ferramenta dona da janela, se ela declarou a permissão.
pub fn require(window: &WebviewWindow, permission: &str) -> Result<String, String> {
    let tool_id = windows::tool_id_from_label(window.label()).ok_or_else(|| {
        format!(
            "a janela '{}' não pertence a uma ferramenta",
            window.label()
        )
    })?;
    let registry = window.state::<Registry>();
    let tool = registry
        .tool(&tool_id)
        .ok_or_else(|| format!("ferramenta '{tool_id}' não registrada"))?;
    check(&tool.manifest, permission)?;
    Ok(tool_id)
}

pub fn check(manifest: &Manifest, permission: &str) -> Result<(), String> {
    if manifest.permissions.iter().any(|p| p == permission) {
        Ok(())
    } else {
        Err(format!(
            "'{}' não declarou a permissão '{permission}'",
            manifest.id
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_allows_only_declared_permissions() {
        let reg = Registry::builtin().unwrap();
        let ports = &reg.tool("dev.ocs.ports").unwrap().manifest;
        assert!(check(ports, "process:list").is_ok());
        assert!(check(ports, "process:kill").is_ok());
        assert!(check(ports, "clipboard:read").is_err());

        let core = &reg.tool("dev.ocs.core").unwrap().manifest;
        assert!(check(core, "process:kill").is_err());
    }
}
