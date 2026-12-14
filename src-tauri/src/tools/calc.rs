//! ocs-calc: a conta roda no JS (`ui/shared/calc.ts`), na paleta ou na janela
//! da calculadora. Aqui só o "copiar resultado" da paleta, que não é uma
//! ferramenta e por isso não passa por `api::require`.

use tauri::WebviewWindow;

use crate::{core::windows::PALETTE, platform};

#[tauri::command]
pub async fn calc_copy(window: WebviewWindow, text: String) -> Result<(), String> {
    if window.label() != PALETTE {
        return Err("comando restrito à paleta".into());
    }
    // Um resultado de conta é curto; nada de usar isto como canal genérico.
    if text.is_empty() || text.len() > 256 {
        return Err("resultado inválido".into());
    }
    platform::set_clipboard_text(&text)
        .map_err(|e| format!("não foi possível copiar para a área de transferência: {e}"))
}
