use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

use super::{
    autostart, hotkeys,
    settings::{SettingsState, Theme},
    updater, windows,
};

const MENU_OPEN_PALETTE: &str = "open-palette";
const MENU_AUTOSTART: &str = "autostart";
const MENU_CHECK_UPDATES: &str = "check-updates";
const MENU_QUIT: &str = "quit";
/// Itens do submenu Tema: id do menu → valor no settings.
const THEMES: [(&str, &str, Theme); 3] = [
    ("theme-system", "Seguir o Windows", Theme::System),
    ("theme-light", "Claro", Theme::Light),
    ("theme-dark", "Escuro", Theme::Dark),
];

/// Cria o ícone da bandeja. É o único elemento de UI vivo em idle.
pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let version = format!("OCS Tools v{}", app.package_info().version);
    let current = app.state::<SettingsState>().get();
    let autostart_on = current.autostart;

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
    let theme_items = THEMES
        .iter()
        .map(|(id, label, theme)| {
            CheckMenuItem::with_id(
                app,
                *id,
                *label,
                true,
                current.theme == *theme,
                None::<&str>,
            )
        })
        .collect::<tauri::Result<Vec<_>>>()?;
    let theme_refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = theme_items
        .iter()
        .map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>)
        .collect();
    let theme_menu = Submenu::with_items(app, "Tema", true, &theme_refs)?;
    let quit = MenuItem::with_id(app, MENU_QUIT, "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &header,
            &PredefinedMenuItem::separator(app)?,
            &open,
            &autostart_item,
            &theme_menu,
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
            id => {
                if let Some(i) = THEMES.iter().position(|(tid, ..)| *tid == id) {
                    set_theme(app, &theme_items, i);
                }
            }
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

/// Grava o tema, marca só o item escolhido (o clique alterna o próprio check)
/// e aplica nas janelas abertas.
fn set_theme(app: &AppHandle, items: &[CheckMenuItem<tauri::Wry>], chosen: usize) {
    let theme = THEMES[chosen].2;
    if let Err(err) = app.state::<SettingsState>().update(|s| s.theme = theme) {
        eprintln!("settings: {err}");
    }
    let saved = app.state::<SettingsState>().get().theme;
    for (item, (.., t)) in items.iter().zip(THEMES) {
        let _ = item.set_checked(t == saved);
    }
    windows::apply_theme(app);
}
