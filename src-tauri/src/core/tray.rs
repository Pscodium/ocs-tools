use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

use super::{autostart, hotkeys, settings::SettingsState, updater, windows};

const MENU_OPEN_PALETTE: &str = "open-palette";
const MENU_AUTOSTART: &str = "autostart";
const MENU_CHECK_UPDATES: &str = "check-updates";
const MENU_QUIT: &str = "quit";

/// Cria o ícone da bandeja. É o único elemento de UI vivo em idle.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let version = format!("OCS Tools v{}", app.package_info().version);
    let autostart_on = app.state::<SettingsState>().get().autostart;

    let header = MenuItem::with_id(app, "version", version, false, None::<&str>)?;
    // `\t` alinha o atalho à direita no menu do Windows (só texto, não registra nada).
    let open_label = match hotkeys::palette_label() {
        hk if hk.is_empty() => "Abrir paleta".to_string(),
        hk => format!("Abrir paleta\t{hk}"),
    };
    let open = MenuItem::with_id(app, MENU_OPEN_PALETTE, open_label, true, None::<&str>)?;
    let autostart_item = CheckMenuItem::with_id(
        app,
        MENU_AUTOSTART,
        "Iniciar com o Windows",
        true,
        autostart_on,
        None::<&str>,
    )?;
    let updates = MenuItem::with_id(
        app,
        MENU_CHECK_UPDATES,
        "Procurar atualizações",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &header,
            &PredefinedMenuItem::separator(app)?,
            &open,
            &autostart_item,
            &updates,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("OCS Tools")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            MENU_OPEN_PALETTE => windows::open_palette(app),
            MENU_AUTOSTART => {
                // O item já alternou o próprio check; desfaz se falhar.
                let wanted = autostart_item.is_checked().unwrap_or(false);
                if let Err(err) = autostart::set(app, wanted) {
                    eprintln!("autostart: {err}");
                    let _ = autostart_item.set_checked(!wanted);
                }
            }
            MENU_CHECK_UPDATES => updater::check_now(app),
            MENU_QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                windows::open_palette(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
