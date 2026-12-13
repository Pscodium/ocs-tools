//! Core API: arquivos (`fs:write`). O caminho sempre vem de um seletor nativo
//! que o usuário confirmou; o plugin nunca escolhe nem vê o caminho.
//! Leitura não precisa de comando: o plugin recebe o `File` por arrastar
//! (drag-drop HTML) ou `<input type="file">`.

use tauri::{ipc::Request, AppHandle, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::api;

const MAX_SAVE: usize = 512 * 1024 * 1024;

/// Nome sugerido seguro (sem pasta nem caracteres proibidos no Windows).
pub fn safe_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() {
        "arquivo".into()
    } else {
        clean
    }
}

/// Mostra "Salvar como" e grava o corpo binário. `Ok(None)` = cancelado;
/// `Ok(Some(nome))` = nome do arquivo gravado (sem a pasta).
/// Cabeçalho `x-ocs-name` (percent-encoded): nome sugerido.
#[tauri::command]
pub async fn fs_save(
    app: AppHandle,
    window: WebviewWindow,
    request: Request<'_>,
) -> Result<Option<String>, String> {
    api::require(&window, "fs:write")?;
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("envie o conteúdo como Uint8Array".into());
    };
    if bytes.len() > MAX_SAVE {
        return Err("arquivo grande demais".into());
    }
    let suggested = request
        .headers()
        .get("x-ocs-name")
        .and_then(|v| v.to_str().ok())
        .map(pct_decode)
        .map(|n| safe_name(&n))
        .unwrap_or_else(|| "arquivo".into());
    let mut dialog = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Salvar")
        .set_file_name(&suggested);
    if let Some((_, ext)) = suggested.rsplit_once('.') {
        dialog = dialog.add_filter(ext.to_uppercase(), &[ext]);
    }
    let Some(path) = dialog.blocking_save_file().and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    std::fs::write(&path, bytes).map_err(|e| format!("não foi possível salvar: {e}"))?;
    Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
}

fn pct_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if let Some(b) = s
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_sanitized() {
        assert_eq!(safe_name("..\\..\\Windows\\x.exe"), "x.exe");
        assert_eq!(safe_name("a/b/c:d?.png"), "c_d_.png");
        assert_eq!(safe_name("..."), "arquivo");
        assert_eq!(safe_name(""), "arquivo");
        assert_eq!(pct_decode("foto%20f%C3%A9rias.webp"), "foto férias.webp");
        assert_eq!(pct_decode("100%"), "100%");
    }
}
