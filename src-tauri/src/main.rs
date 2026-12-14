// Sem console no Windows em release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod core;
mod platform;
mod plugins;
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
            tools::ocr::ocr_region,
            api::clipboard::clipboard_write_image,
            api::fs::fs_save,
            tools::share::share_state,
            tools::share::share_pick_files,
            tools::share::share_remove,
            tools::share::share_select_interface,
            tools::share::share_extend,
            tools::share::share_stop,
            tools::share::share_add_paths,
            tools::receive::receive_start,
            tools::receive::receive_state,
            tools::receive::receive_select_interface,
            tools::receive::receive_extend,
            tools::receive::receive_pick_folder,
            tools::receive::receive_open_folder,
            tools::receive::receive_set_folder,
            tools::drop::drop_state,
            tools::drop::drop_remove,
            tools::drop::drop_clear,
            tools::drop::drop_drag_out,
            tools::drop::drop_add_paths,
            api::screen::screen_frame,
            api::clipboard::clipboard_write_text,
            api::storage::storage_get,
            api::storage::storage_set,
            api::clipboard::clipboard_read_text,
            api::shell::shell_open,
            api::qr::qr_svg,
            api::window::window_close,
            api::window::window_show,
            api::window::window_set_size,
            api::window::window_start_dragging,
            api::window::window_set_always_on_top,
            tools::note::note_load,
            tools::note::note_save,
            tools::note::note_open_folder,
            tools::calc::calc_copy,
            tools::env::env_list,
            plugins::commands::plugins_list,
            plugins::commands::plugins_install,
            plugins::commands::plugins_uninstall,
            plugins::commands::plugins_open_folder,
            plugins::commands::plugins_install_path,
            plugins::store::store_catalog,
            plugins::store::store_install,
        ])
        .register_uri_scheme_protocol(plugins::protocol::SCHEME, plugins::protocol::handle)
        .manage(api::screen::Captures::default())
        .manage(tools::pin::Pins::default())
        .manage(tools::share::Share::default())
        .manage(tools::receive::Receive::default())
        .manage(tools::drop::Shelf::default())
        .setup(|app| {
            let settings = core::settings::SettingsState::load(app.handle())?;
            app.manage(settings);
            let registry = core::registry::Registry::builtin().map_err(|e| e.to_string())?;
            plugins::load_into(app.handle(), &registry); // antes dos atalhos: plugins têm os seus
            app.manage(registry);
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
