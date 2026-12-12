//! ocs-pin: recorta uma área do frame congelado e a fixa numa janela
//! flutuante always-on-top. A imagem fica em memória só enquanto o pin existe.

use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU32, Ordering},
        Mutex,
    },
};

use tauri::{ipc::Response, AppHandle, State, WebviewWindow};

use crate::{
    api::{
        self,
        screen::{self, Captures},
    },
    core::windows,
    platform::Frame,
};

pub const TOOL_ID: &str = "dev.ocs.pin";

/// Recortes aguardando a janela do pin buscar (`pin_image` os retira daqui).
#[derive(Default)]
pub struct Pins(Mutex<HashMap<String, Frame>>);

impl Pins {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Frame>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn remove(&self, label: &str) -> Option<Frame> {
        self.lock().remove(label)
    }
}

/// Recorte em pixels do frame. Fora dos limites é erro (a UI já limita).
pub fn crop(frame: &Frame, x: u32, y: u32, width: u32, height: u32) -> Result<Frame, String> {
    let fits = width > 0
        && height > 0
        && x.checked_add(width).is_some_and(|r| r <= frame.width)
        && y.checked_add(height).is_some_and(|b| b <= frame.height);
    if !fits {
        return Err("área fora da tela capturada".into());
    }
    let stride = frame.width as usize * 4;
    let row_len = width as usize * 4;
    let mut rgba = Vec::with_capacity(row_len * height as usize);
    for row in y as usize..(y + height) as usize {
        let start = row * stride + x as usize * 4;
        rgba.extend_from_slice(&frame.rgba[start..start + row_len]);
    }
    Ok(Frame {
        width,
        height,
        rgba,
    })
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Chamado pelo overlay de seleção do pin com a área em pixels físicos do frame.
#[tauri::command]
pub async fn pin_create(
    app: AppHandle,
    window: WebviewWindow,
    captures: State<'_, Captures>,
    pins: State<'_, Pins>,
    region: Region,
) -> Result<(), String> {
    let Region {
        x,
        y,
        width,
        height,
    } = region;
    if api::require(&window, "screen:capture")? != TOOL_ID {
        return Err("comando restrito ao pin".into());
    }
    let (origin, image) = captures
        .with(window.label(), |c| {
            crop(&c.frame, x, y, width, height).map(|f| (c.origin, f))
        })
        .ok_or("nenhuma captura para esta janela")??;

    static NEXT: AtomicU32 = AtomicU32::new(1);
    let label = format!(
        "{}:{}",
        windows::tool_label(TOOL_ID),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    pins.lock().insert(label.clone(), image);
    let position = (origin.0 + x as i32, origin.1 + y as i32);
    windows::open_pin(&app, &label, position, (width, height)).inspect_err(|_| {
        pins.remove(&label);
    })
}

/// Imagem do pin que chama. Entregue uma vez; depois só o JS a guarda.
#[tauri::command]
pub async fn pin_image(window: WebviewWindow, pins: State<'_, Pins>) -> Result<Response, String> {
    api::require(&window, "screen:capture")?;
    pins.remove(window.label())
        .map(|f| Response::new(screen::encode(&f)))
        .ok_or_else(|| "imagem do pin já entregue ou inexistente".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frame 3×2 onde cada pixel guarda o próprio índice no canal R.
    fn frame() -> Frame {
        let rgba = (0..6u8).flat_map(|i| [i, 0, 0, 255]).collect();
        Frame {
            width: 3,
            height: 2,
            rgba,
        }
    }

    #[test]
    fn crop_copies_the_right_rows() {
        let c = crop(&frame(), 1, 0, 2, 2).unwrap();
        assert_eq!((c.width, c.height), (2, 2));
        let reds: Vec<u8> = c.rgba.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds, [1, 2, 4, 5]);
    }

    #[test]
    fn crop_rejects_out_of_bounds_and_empty() {
        assert!(crop(&frame(), 2, 0, 2, 1).is_err());
        assert!(crop(&frame(), 0, 1, 1, 2).is_err());
        assert!(crop(&frame(), 0, 0, 0, 1).is_err());
        assert!(crop(&frame(), u32::MAX, 0, 2, 1).is_err());
    }
}
