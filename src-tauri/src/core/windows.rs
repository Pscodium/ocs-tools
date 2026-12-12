//! Criação e destruição lazy de janelas (ADR 0002).
//! Nenhuma janela existe em idle; fechar = destruir a webview.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const PALETTE: &str = "palette";

/// Trata `--open <alvo>` da linha de comando (primeira execução ou repassado
/// pelo single-instance). Segunda execução sem argumento abre a paleta.
pub fn handle_args(app: &AppHandle, argv: &[String], second_instance: bool) {
    match open_target(argv) {
        Some(PALETTE) => open_palette(app),
        Some(other) => eprintln!("--open {other}: alvo desconhecido"),
        None if second_instance => open_palette(app),
        None => {}
    }
}

fn open_target(argv: &[String]) -> Option<&str> {
    let i = argv.iter().position(|a| a == "--open")?;
    argv.get(i + 1).map(String::as_str)
}

pub fn open_palette(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PALETTE) {
        let _ = window.set_focus();
        return;
    }

    let built =
        WebviewWindowBuilder::new(app, PALETTE, WebviewUrl::App("palette/index.html".into()))
            .title("OCS Tools")
            .inner_size(640.0, 400.0)
            .resizable(false)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .center()
            .focused(true)
            .build();

    match built {
        Ok(window) => {
            // Perdeu o foco → destrói (comportamento de launcher).
            let handle = app.clone();
            window.on_window_event(move |event| match event {
                WindowEvent::Focused(false) => {
                    if let Some(w) = handle.get_webview_window(PALETTE) {
                        let _ = w.close();
                    }
                }
                WindowEvent::Destroyed => on_destroyed(&handle, PALETTE),
                _ => {}
            });
        }
        Err(err) => eprintln!("falha ao abrir a paleta: {err}"),
    }
}

/// Toda janela chama isto ao ser destruída. Se era a última, devolve a
/// memória ociosa ao SO para voltar ao patamar de idle (ADR 0004).
fn on_destroyed(app: &AppHandle, label: &str) {
    let others_alive = app.webview_windows().keys().any(|l| l != label);
    if !others_alive {
        crate::platform::trim_memory();
    }
}

#[cfg(test)]
mod tests {
    use super::open_target;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn open_target_reads_value_after_flag() {
        assert_eq!(
            open_target(&args(&["ocs-tools.exe", "--open", "palette"])),
            Some("palette")
        );
    }

    #[test]
    fn open_target_none_without_flag_or_value() {
        assert_eq!(open_target(&args(&["ocs-tools.exe"])), None);
        assert_eq!(open_target(&args(&["ocs-tools.exe", "--open"])), None);
    }
}
