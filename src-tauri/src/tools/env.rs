//! ocs-env: lista as variáveis de ambiente do usuário e do sistema (só leitura).
//! Lido do registro a cada chamada; nada fica em memória depois que a janela fecha.

use serde::Serialize;
use tauri::WebviewWindow;

use crate::{
    api,
    platform::{self, EnvVar},
};

pub const TOOL_ID: &str = "dev.ocs.env";

#[derive(Serialize)]
pub struct EnvList {
    user: Vec<EnvVar>,
    system: Vec<EnvVar>,
}

/// Restrito ao ocs-env: as variáveis podem ter segredos (tokens, senhas).
#[tauri::command]
pub async fn env_list(window: WebviewWindow) -> Result<EnvList, String> {
    if api::require(&window, "clipboard:write")? != TOOL_ID {
        return Err("comando restrito ao ocs-env".into());
    }
    let read = |system| {
        platform::env_vars(system).map_err(|e| format!("não foi possível ler as variáveis: {e}"))
    };
    Ok(EnvList {
        user: read(false)?,
        system: read(true)?,
    })
}
