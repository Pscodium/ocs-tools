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
            "screen_frame",
            "clipboard_write_text",
            "storage_get",
            "storage_set",
        ]),
    ))
    .expect("falha no tauri-build");
}
