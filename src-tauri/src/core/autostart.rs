//! Iniciar com o sistema. `settings.autostart` é a fonte da verdade;
//! o registro do SO é sincronizado com ele no start.

use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

use super::settings::SettingsState;

/// No start: aplica o que está em settings. `enable()` é reaplicado para
/// corrigir o caminho do executável caso o app tenha mudado de pasta.
pub fn sync(app: &AppHandle) {
    let wanted = app.state::<SettingsState>().get().autostart;
    let launcher = app.autolaunch();
    let result = if wanted {
        launcher.enable()
    } else if launcher.is_enabled().unwrap_or(false) {
        launcher.disable()
    } else {
        Ok(())
    };
    if let Err(err) = result {
        eprintln!("autostart: {err}");
    }
}

/// Liga/desliga e persiste em settings.
pub fn set(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(|e| e.to_string())?;

    app.state::<SettingsState>()
        .update(|s| s.autostart = enabled)
        .map_err(|e| e.to_string())
}
