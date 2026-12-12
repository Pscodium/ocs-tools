//! Atalhos globais. O SO avisa quando o atalho é pressionado (RegisterHotKey no
//! Windows): nenhum polling, custo zero em idle.

use std::{collections::BTreeMap, sync::OnceLock};

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use super::{registry::Registry, settings::SettingsState, windows};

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

    let overrides = app.state::<SettingsState>().get().hotkeys;
    for binding in tool_bindings(&app.state::<Registry>(), &overrides) {
        if let Err(err) = register_tool(app, &binding) {
            eprintln!(
                "atalho '{}' de {}/{}: {err}",
                binding.hotkey, binding.tool_id, binding.command_id
            );
        }
    }
}

#[derive(Debug, PartialEq)]
struct ToolBinding {
    tool_id: String,
    command_id: String,
    hotkey: String,
}

/// Atalho de cada comando: o de `settings.hotkeys` se houver (`""` desliga),
/// senão o `default` do manifest.
fn tool_bindings(registry: &Registry, overrides: &BTreeMap<String, String>) -> Vec<ToolBinding> {
    registry
        .hotkeys()
        .filter_map(|(tool_id, spec)| {
            let key = format!("{tool_id}/{}", spec.command);
            let hotkey = match overrides.get(&key) {
                Some(custom) => custom.clone(),
                None => spec.default.clone()?,
            };
            (!hotkey.trim().is_empty()).then(|| ToolBinding {
                tool_id: tool_id.to_string(),
                command_id: spec.command.clone(),
                hotkey,
            })
        })
        .collect()
}

fn register_tool(app: &AppHandle, binding: &ToolBinding) -> Result<(), String> {
    let shortcut: Shortcut = binding
        .hotkey
        .parse()
        .map_err(|e| format!("formato inválido ({e})"))?;
    let (tool_id, command_id) = (binding.tool_id.clone(), binding.command_id.clone());
    app.global_shortcut()
        .on_shortcut(shortcut, move |app, _shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            let registry = app.state::<Registry>();
            if let Some((tool, cmd)) = registry.find(&tool_id, &command_id) {
                if let Err(err) = windows::launch(app, tool, cmd) {
                    eprintln!("{tool_id}/{command_id}: {err}");
                }
            }
        })
        .map_err(|e| format!("indisponível ({e})"))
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
    fn tool_bindings_use_manifest_default_unless_overridden() {
        use super::{tool_bindings, BTreeMap, Registry};
        let reg = Registry::builtin().unwrap();
        let defaults = tool_bindings(&reg, &BTreeMap::new());
        let pick = defaults
            .iter()
            .find(|b| b.tool_id == "dev.ocs.pick")
            .expect("pick tem atalho padrão");
        assert!(pick.hotkey.parse::<Shortcut>().is_ok());

        let custom = BTreeMap::from([
            ("dev.ocs.pick/pick".to_string(), "Super+C".to_string()),
            ("dev.ocs.pin/pin".to_string(), String::new()),
        ]);
        let bindings = tool_bindings(&reg, &custom);
        assert!(bindings
            .iter()
            .any(|b| b.tool_id == "dev.ocs.pick" && b.hotkey == "Super+C"));
        assert!(!bindings.iter().any(|b| b.tool_id == "dev.ocs.pin"));
    }

    #[test]
    fn manifest_default_hotkeys_parse() {
        let reg = super::Registry::builtin().unwrap();
        for (_, spec) in reg.hotkeys() {
            if let Some(hk) = &spec.default {
                assert!(hk.parse::<Shortcut>().is_ok(), "{hk}");
            }
        }
    }

    #[test]
    fn garbage_hotkey_fails() {
        assert!("Ctrl+Banana".parse::<Shortcut>().is_err());
    }
}
