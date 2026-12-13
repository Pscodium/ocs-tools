//! ocs-ocr: seleciona uma área do frame congelado, reconhece o texto com o OCR
//! do Windows e copia. Nada fica vivo depois que o overlay fecha (ADR 0016).

use tauri::{State, WebviewWindow};

use crate::{
    api::{self, screen::Captures},
    platform,
    tools::pin::{crop, Region},
};

pub const TOOL_ID: &str = "dev.ocs.ocr";

/// Reconhece o texto da área (px físicos do frame) e copia. Devolve o texto.
#[tauri::command]
pub async fn ocr_region(
    window: WebviewWindow,
    captures: State<'_, Captures>,
    region: Region,
) -> Result<String, String> {
    if api::require(&window, "screen:capture")? != TOOL_ID {
        return Err("comando restrito ao ocs-ocr".into());
    }
    api::require(&window, "clipboard:write")?;
    let image = captures
        .with(window.label(), |c| {
            crop(&c.frame, region.x, region.y, region.width, region.height)
        })
        .ok_or("nenhuma captura para esta janela")??;
    let text = tauri::async_runtime::spawn_blocking(move || platform::recognize_text(&image))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("OCR falhou: {e}"))?;
    let text = text.trim().to_string();
    if !text.is_empty() {
        platform::set_clipboard_text(&text).map_err(|e| format!("não foi possível copiar: {e}"))?;
    }
    Ok(text)
}
