//! Core API: QR code em SVG (`ocs.qr.svg`). Computação pura, sem acesso a nada
//! do sistema: não exige permissão, só que a janela seja de uma ferramenta.
//! Reusa a crate `qrcode` que o share já traz (custo zero no binário).

use tauri::WebviewWindow;

use crate::api;

/// Máximo de bytes num QR versão 40, nível L, modo byte.
pub const MAX_BYTES: usize = 2953;

pub fn svg(text: &str) -> Result<String, String> {
    if text.is_empty() {
        return Err("texto vazio".into());
    }
    if text.len() > MAX_BYTES {
        return Err(format!(
            "texto grande demais para um QR ({} de no máximo {MAX_BYTES} bytes)",
            text.len()
        ));
    }
    // Nível M quando couber (aguenta melhor tela suja/reflexo); senão L.
    let code = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M)
        .or_else(|_| {
            qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::L)
        })
        .map_err(|e| format!("não foi possível gerar o QR: {e}"))?;
    Ok(code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(220, 220)
        .dark_color(qrcode::render::svg::Color("#000000"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .build())
}

#[tauri::command]
pub async fn qr_svg(window: WebviewWindow, text: String) -> Result<String, String> {
    api::owner(&window)?;
    svg(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_svg_and_rejects_bad_input() {
        assert!(svg("https://example.com").unwrap().contains("<svg"));
        assert!(svg(&"a".repeat(MAX_BYTES)).is_ok());
        assert!(svg(&"a".repeat(MAX_BYTES + 1))
            .unwrap_err()
            .contains("grande demais"));
        assert!(svg("").is_err());
    }
}
