//! Core API: a janela da própria ferramenta (plugins). Só age na janela que
//! chama; redimensionar e arrastar exigem `window`.

use tauri::{LogicalSize, WebviewWindow};

use crate::api;

#[tauri::command]
pub async fn window_close(window: WebviewWindow) -> Result<(), String> {
    api::owner(&window)?;
    window.close().map_err(|e| e.to_string())
}

/// Overlays de plugin nascem invisíveis: o plugin chama isto depois de desenhar.
#[tauri::command]
pub async fn window_show(window: WebviewWindow) -> Result<(), String> {
    api::owner(&window)?;
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn window_set_size(window: WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    api::require(&window, "window")?;
    if !(width >= 100.0 && height >= 60.0 && width <= 8192.0 && height <= 8192.0) {
        return Err("tamanho de janela inválido".into());
    }
    window
        .set_size(LogicalSize::new(width, height))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn window_start_dragging(window: WebviewWindow) -> Result<(), String> {
    api::require(&window, "window")?;
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn window_set_always_on_top(window: WebviewWindow, value: bool) -> Result<(), String> {
    api::require(&window, "window")?;
    window.set_always_on_top(value).map_err(|e| e.to_string())
}
