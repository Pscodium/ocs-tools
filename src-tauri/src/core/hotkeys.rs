//! Atalhos globais. O SO avisa quando o atalho é pressionado (RegisterHotKey no
//! Windows): nenhum polling, custo zero em idle.

use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
};

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use super::{
    registry::{CommandSpec, Registry, Tool},
    settings::SettingsState,
    windows,
};

/// Resultado do registro, mostrado no menu da tray.
static PALETTE_HOTKEY: OnceLock<Result<String, String>> = OnceLock::new();

/// Atalhos de ferramenta registrados agora: `"<tool-id>/<command-id>"` → atalho.
static BINDINGS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

fn bindings() -> std::sync::MutexGuard<'static, BTreeMap<String, String>> {
    BINDINGS.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn binding_key(tool_id: &str, command_id: &str) -> String {
    format!("{tool_id}/{command_id}")
}

/// Atalho em uso por um comando (para a paleta mostrar).
pub fn current(tool_id: &str, command_id: &str) -> Option<String> {
    bindings().get(&binding_key(tool_id, command_id)).cloned()
}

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
        match register_tool(app, &binding) {
            Ok(()) => {
                bindings().insert(
                    binding_key(&binding.tool_id, &binding.command_id),
                    binding.hotkey,
                );
            }
            Err(err) => eprintln!(
                "atalho '{}' de {}/{}: {err}",
                binding.hotkey, binding.tool_id, binding.command_id
            ),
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
        .into_iter()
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

/// Enquanto a paleta captura um atalho novo, os globais saem do ar: senão o
/// SO entrega a combinação ao app (ex.: Ctrl+Alt+C abriria o pick) e a
/// webview nunca vê a tecla. `false` registra tudo de novo.
pub fn set_capturing(app: &AppHandle, capturing: bool) {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    if capturing {
        return;
    }
    if let Some(Ok(palette)) = PALETTE_HOTKEY.get() {
        let _ = register_palette(app, palette);
    }
    let current: Vec<(String, String)> = bindings()
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    for (key, hotkey) in current {
        if let Some((tool_id, command_id)) = key.split_once('/') {
            let binding = ToolBinding {
                tool_id: tool_id.into(),
                command_id: command_id.into(),
                hotkey,
            };
            if let Err(err) = register_tool(app, &binding) {
                eprintln!("atalho '{}': {err}", binding.hotkey);
            }
        }
    }
}

/// Liga os atalhos de uma ferramenta recém-instalada (plugin).
pub fn register_tool_defaults(app: &AppHandle, tool_id: &str) {
    let overrides = app.state::<SettingsState>().get().hotkeys;
    for binding in tool_bindings(&app.state::<Registry>(), &overrides) {
        if binding.tool_id != tool_id {
            continue;
        }
        match register_tool(app, &binding) {
            Ok(()) => {
                bindings().insert(
                    binding_key(&binding.tool_id, &binding.command_id),
                    binding.hotkey,
                );
            }
            Err(err) => eprintln!("atalho '{}' de {tool_id}: {err}", binding.hotkey),
        }
    }
}

/// Desliga os atalhos de uma ferramenta (plugin removido ou atualizado).
pub fn unregister_tool(app: &AppHandle, tool_id: &str) {
    let prefix = format!("{tool_id}/");
    let removed: Vec<String> = {
        let mut map = bindings();
        let keys: Vec<String> = map
            .keys()
            .filter(|k| k.starts_with(&prefix))
            .cloned()
            .collect();
        keys.iter().filter_map(|k| map.remove(k)).collect()
    };
    for hotkey in removed {
        if let Ok(sc) = parse(&hotkey) {
            let _ = app.global_shortcut().unregister(sc);
        }
    }
}

fn parse(hotkey: &str) -> Result<Shortcut, String> {
    hotkey
        .parse()
        .map_err(|e| format!("atalho inválido '{hotkey}' ({e})"))
}

/// Troca o atalho de um comando em tempo de execução e grava em `settings.hotkeys`.
/// `None` = volta ao padrão do manifest; `Some("")` = desliga. Devolve o atalho final.
pub fn set_tool_hotkey(
    app: &AppHandle,
    tool: &Tool,
    cmd: &CommandSpec,
    requested: Option<String>,
) -> Result<Option<String>, String> {
    let tool_id = tool.manifest.id.as_str();
    let key = binding_key(tool_id, &cmd.id);
    let default = tool
        .manifest
        .hotkeys
        .iter()
        .find(|h| h.command == cmd.id)
        .and_then(|h| h.default.clone());
    let target = match &requested {
        None => default,
        Some(s) if s.trim().is_empty() => None,
        Some(s) => Some(s.trim().to_string()),
    };
    let new_shortcut = target.as_deref().map(parse).transpose()?;

    if let Some(sc) = &new_shortcut {
        if let Some(Ok(palette)) = PALETTE_HOTKEY.get() {
            if parse(palette).ok().as_ref() == Some(sc) {
                return Err(format!("{palette} já é o atalho da paleta"));
            }
        }
        let registry = app.state::<Registry>();
        for (other, hk) in bindings().iter() {
            if *other != key && parse(hk).ok().as_ref() == Some(sc) {
                let name = other
                    .split_once('/')
                    .and_then(|(t, c)| registry.find(t, c))
                    .map(|(_, c)| c.title.clone())
                    .unwrap_or_else(|| other.clone());
                return Err(format!("{hk} já é usado por \"{name}\""));
            }
        }
    }

    let old = bindings().get(&key).cloned();
    let unchanged = old.as_deref().map(parse).transpose().ok().flatten() == new_shortcut;
    if !unchanged {
        if let Some(old) = &old {
            if let Ok(sc) = parse(old) {
                let _ = app.global_shortcut().unregister(sc);
            }
        }
        if let Some(hotkey) = &target {
            let binding = ToolBinding {
                tool_id: tool_id.to_string(),
                command_id: cmd.id.clone(),
                hotkey: hotkey.clone(),
            };
            if let Err(err) = register_tool(app, &binding) {
                // Outro app já usa o atalho: volta o anterior.
                if let Some(old) = old {
                    let _ = register_tool(
                        app,
                        &ToolBinding {
                            hotkey: old,
                            ..binding
                        },
                    );
                }
                return Err(err);
            }
        }
        match &target {
            Some(hk) => bindings().insert(key.clone(), hk.clone()),
            None => bindings().remove(&key),
        };
    }

    app.state::<SettingsState>()
        .update(|s| match &requested {
            None => {
                s.hotkeys.remove(&key);
            }
            Some(_) => {
                s.hotkeys
                    .insert(key.clone(), target.clone().unwrap_or_default());
            }
        })
        .map_err(|e| format!("não foi possível salvar o atalho: {e}"))?;
    Ok(target)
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
                if let Err(err) = windows::launch(app, &tool, &cmd) {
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

/// Atalho da paleta registrado com sucesso, se houver.
pub fn palette_hotkey() -> Option<String> {
    PALETTE_HOTKEY.get()?.as_ref().ok().cloned()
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

    /// O que a paleta gera ao capturar teclas (`ui/palette/hotkey.ts`) precisa parsear.
    #[test]
    fn palette_captured_accelerators_parse() {
        for hk in [
            "Ctrl+Alt+C",
            "Ctrl+Shift+1",
            "Alt+F4",
            "F8",
            "Super+Shift+ArrowUp",
            "Ctrl+Alt+Space",
            "Ctrl+Numpad5",
            "Ctrl+Alt+Minus",
            "Ctrl+Comma",
            "Ctrl+Backquote",
        ] {
            assert!(hk.parse::<Shortcut>().is_ok(), "{hk}");
        }
    }

    #[test]
    fn garbage_hotkey_fails() {
        assert!("Ctrl+Banana".parse::<Shortcut>().is_err());
    }
}
