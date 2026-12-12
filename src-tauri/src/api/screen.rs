//! Core API: captura de tela (`screen:capture`). O monitor é capturado uma vez
//! quando o overlay abre; o frame vive só enquanto a janela dele existe.

use std::{collections::HashMap, sync::Mutex};

use tauri::{ipc::Response, State, WebviewWindow};

use crate::{api, platform::Frame};

/// Frame congelado de um overlay e a posição física do monitor capturado.
pub struct Capture {
    pub origin: (i32, i32),
    pub frame: Frame,
}

/// Capturas vivas, por label da janela dona. Vazio em idle.
#[derive(Default)]
pub struct Captures(Mutex<HashMap<String, Capture>>);

impl Captures {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Capture>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn insert(&self, label: String, capture: Capture) {
        self.lock().insert(label, capture);
    }

    /// Chamado no `Destroyed` da janela: libera o frame.
    pub fn remove(&self, label: &str) {
        self.lock().remove(label);
    }

    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    pub fn with<T>(&self, label: &str, f: impl FnOnce(&Capture) -> T) -> Option<T> {
        self.lock().get(label).map(f)
    }
}

/// Formato binário do IPC: largura e altura (u32 little-endian) + RGBA.
pub fn encode(frame: &Frame) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 + frame.rgba.len());
    bytes.extend_from_slice(&frame.width.to_le_bytes());
    bytes.extend_from_slice(&frame.height.to_le_bytes());
    bytes.extend_from_slice(&frame.rgba);
    bytes
}

/// Frame capturado para a janela que chama. Volta como `ArrayBuffer` no JS.
#[tauri::command]
pub async fn screen_frame(
    window: WebviewWindow,
    captures: State<'_, Captures>,
) -> Result<Response, String> {
    api::require(&window, "screen:capture")?;
    captures
        .with(window.label(), |c| Response::new(encode(&c.frame)))
        .ok_or_else(|| "nenhuma captura para esta janela".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_prefixes_size() {
        let frame = Frame {
            width: 2,
            height: 1,
            rgba: vec![1, 2, 3, 255, 4, 5, 6, 255],
        };
        let bytes = encode(&frame);
        assert_eq!(&bytes[..8], &[2, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(&bytes[8..], &frame.rgba[..]);
    }
}
