fn main() {
    // Comandos do app declarados no manifest: cada um vira uma permissão
    // `allow-<comando>` que precisa estar numa capability para ser chamado.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "registry_list",
            "run_command",
            "hotkey_set",
            "hotkey_capture",
            "ports_list",
            "ports_kill",
            "pin_create",
            "pin_image",
            "share_state",
            "share_pick_files",
            "share_remove",
            "share_select_interface",
            "share_extend",
            "share_stop",
            "share_add_paths",
            "drop_state",
            "drop_remove",
            "drop_clear",
            "drop_drag_out",
            "drop_add_paths",
            "screen_frame",
            "clipboard_write_text",
            "storage_get",
            "storage_set",
            "clipboard_read_text",
            "shell_open",
            "window_close",
            "window_show",
            "window_set_size",
            "window_start_dragging",
            "plugins_list",
            "plugins_install",
            "plugins_uninstall",
            "plugins_open_folder",
            "plugins_install_path",
        ]),
    ))
    .expect("falha no tauri-build");
}
