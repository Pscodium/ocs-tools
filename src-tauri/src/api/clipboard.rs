//! Core API: área de transferência (`clipboard:write`).

use tauri::WebviewWindow;

use crate::{api, platform};

#[tauri::command]
pub async fn clipboard_read_text(window: WebviewWindow) -> Result<Option<String>, String> {
    api::require(&window, "clipboard:read")?;
    platform::get_clipboard_text()
        .map_err(|e| format!("não foi possível ler a área de transferência: {e}"))
}

#[tauri::command]
pub async fn clipboard_write_text(window: WebviewWindow, text: String) -> Result<(), String> {
    api::require(&window, "clipboard:write")?;
    platform::set_clipboard_text(&text)
        .map_err(|e| format!("não foi possível copiar para a área de transferência: {e}"))
}
