// Sem console no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod core;
mod platform;
mod tools;

use tauri::{Manager, RunEvent};

fn main() {
    tauri::Builder::default()
        // Precisa ser o primeiro plugin: a segunda execução só repassa os args e sai.
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            core::windows::handle_args(app, &argv, true);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            core::palette::registry_list,
            core::palette::run_command,
            core::palette::hotkey_set,
            core::palette::hotkey_capture,
            tools::ports::ports_list,
            tools::ports::ports_kill,
            tools::pin::pin_create,
            tools::pin::pin_image,
            tools::share::share_state,
            tools::share::share_pick_files,
            tools::share::share_remove,
            tools::share::share_select_interface,
            tools::share::share_extend,
            tools::share::share_stop,
            tools::share::share_add_paths,
            api::screen::screen_frame,
            api::clipboard::clipboard_write_text,
            api::storage::storage_get,
            api::storage::storage_set,
        ])
        .manage(api::screen::Captures::default())
        .manage(tools::pin::Pins::default())
        .manage(tools::share::Share::default())
        .setup(|app| {
            let settings = core::settings::SettingsState::load(app.handle())?;
            app.manage(settings);
            app.manage(core::registry::Registry::builtin().map_err(|e| e.to_string())?);
            core::autostart::sync(app.handle());
            core::hotkeys::register(app.handle()); // antes da tray: o menu mostra o atalho
            core::tray::create(app.handle())?;
            core::updater::schedule_startup_check(app.handle());

            let argv: Vec<String> = std::env::args().collect();
            core::windows::handle_args(app.handle(), &argv, false);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("falha ao iniciar o ocs-tools")
        .run(|_app, event| {
            // Fechar a última janela não encerra o app: ele vive na tray.
            // `app.exit(code)` (menu Sair) chega com `code: Some(_)` e passa.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
