//! Core API: área de transferência (`clipboard:write`).

use tauri::{ipc::Request, WebviewWindow};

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

/// Imagem no formato do `screen_frame`: u32 largura, u32 altura (LE) + RGBA,
/// enviada como corpo binário (`Uint8Array`), sem JSON.
#[tauri::command]
pub async fn clipboard_write_image(
    window: WebviewWindow,
    request: Request<'_>,
) -> Result<(), String> {
    api::require(&window, "clipboard:write")?;
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("envie a imagem como Uint8Array".into());
    };
    let (width, height, rgba) = decode_image(bytes)?;
    platform::set_clipboard_image(width, height, rgba)
        .map_err(|e| format!("não foi possível copiar a imagem: {e}"))
}

pub fn decode_image(bytes: &[u8]) -> Result<(u32, u32, &[u8]), String> {
    let header = bytes.get(..8).ok_or("imagem sem cabeçalho")?;
    let width = u32::from_le_bytes(header[..4].try_into().unwrap_or_default());
    let height = u32::from_le_bytes(header[4..].try_into().unwrap_or_default());
    let len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .filter(|&n| n > 0 && n <= 512 * 1024 * 1024)
        .ok_or("tamanho de imagem inválido")?;
    let rgba = &bytes[8..];
    if rgba.len() != len {
        return Err("tamanho dos pixels não bate com largura × altura".into());
    }
    Ok((width, height, rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_checks_size() {
        let mut ok = vec![2, 0, 0, 0, 1, 0, 0, 0];
        ok.extend_from_slice(&[9; 8]);
        assert_eq!(decode_image(&ok).unwrap().0, 2);
        assert!(decode_image(&ok[..12]).is_err());
        assert!(decode_image(&[0; 8]).is_err());
        assert!(decode_image(&[1, 2]).is_err());
    }
}
