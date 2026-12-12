fn main() {
    // Comandos do app declarados no manifest: cada um vira uma permissão
    // `allow-<comando>` que precisa estar numa capability para ser chamado.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "registry_list",
            "run_command",
            "ports_list",
            "ports_kill",
        ]),
    ))
    .expect("falha no tauri-build");
}
