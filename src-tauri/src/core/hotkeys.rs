//! Atalhos globais. O SO avisa quando o atalho é pressionado (RegisterHotKey no
//! Windows): nenhum polling, custo zero em idle.

use std::sync::OnceLock;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use super::{settings::SettingsState, windows};

/// Resultado do registro, mostrado no menu da tray.
static PALETTE_HOTKEY: OnceLock<Result<String, String>> = OnceLock::new();

/// Registra o atalho da paleta lido de settings. Falha (formato inválido ou atalho
/// já usado por outro app) não impede o app de subir: fica visível na tray.
pub fn register(app: &AppHandle) {
    let configured = app.state::<SettingsState>().get().palette_hotkey;
    let result = register_palette(app, &configured);
    if let Err(err) = &result {
        eprintln!("atalho da paleta '{configured}': {err}");
    }
    let _ = PALETTE_HOTKEY.set(result);
}

fn register_palette(app: &AppHandle, hotkey: &str) -> Result<String, String> {
    let shortcut: Shortcut = hotkey
        .parse()
        .map_err(|e| format!("formato inválido ({e})"))?;
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                windows::toggle_palette(app);
            }
        })
        .map_err(|e| format!("indisponível ({e})"))?;
    Ok(hotkey.to_string())
}

/// Texto para o menu: "Ctrl+Alt+Space" ou "atalho indisponível".
pub fn palette_label() -> String {
    match PALETTE_HOTKEY.get() {
        Some(Ok(hk)) => hk.clone(),
        Some(Err(_)) => "atalho indisponível".into(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use tauri_plugin_global_shortcut::Shortcut;

    #[test]
    fn default_and_common_hotkeys_parse() {
        for hk in [
            super::super::settings::DEFAULT_PALETTE_HOTKEY,
            "Alt+Space",
            "Super+K",
            "Ctrl+Shift+C",
        ] {
            assert!(hk.parse::<Shortcut>().is_ok(), "{hk}");
        }
    }

    #[test]
    fn garbage_hotkey_fails() {
        assert!("Ctrl+Banana".parse::<Shortcut>().is_err());
    }
}
