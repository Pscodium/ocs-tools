//! Criação e destruição lazy de janelas (ADR 0002).
//! Nenhuma janela existe em idle; fechar = destruir a webview.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use tauri::{
    webview::PageLoadEvent, window::Color, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
};

use super::perf;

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

/// Aceita `--open palette` e `--open=palette`. A segunda forma é a que o
/// msedgedriver (e2e) repassa intacta: ele prefixa `--` em args soltos.
fn open_target(argv: &[String]) -> Option<&str> {
    if let Some(value) = argv.iter().find_map(|a| a.strip_prefix("--open=")) {
        return Some(value);
    }
    let i = argv.iter().position(|a| a == "--open")?;
    argv.get(i + 1).map(String::as_str)
}

/// Atalho global: abre se fechada, fecha se aberta.
pub fn toggle_palette(app: &AppHandle) {
    match app.get_webview_window(PALETTE) {
        Some(window) => {
            let _ = window.close();
        }
        None => open_palette(app),
    }
}

pub fn open_palette(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PALETTE) {
        let _ = window.set_focus();
        return;
    }

    perf::start(PALETTE);
    // Nasce visível com o fundo escuro do tema: a moldura aparece em ~6 ms e o
    // conteúdo chega quando o WebView2 termina de subir (~300 ms, ADR 0007).
    // O blur só fecha depois do primeiro foco, para ignorar eventos da criação.
    let armed = Arc::new(AtomicBool::new(false));
    let built =
        WebviewWindowBuilder::new(app, PALETTE, WebviewUrl::App("palette/index.html".into()))
            .title("OCS Tools")
            .inner_size(640.0, 400.0)
            .resizable(false)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .center()
            .background_color(Color(0x1b, 0x1c, 0x1f, 0xff))
            .on_page_load(move |window, payload| {
                if payload.event() == PageLoadEvent::Started {
                    perf::mark(window.app_handle(), PALETTE, "page-started");
                }
                if payload.event() == PageLoadEvent::Finished {
                    let _ = window.set_focus();
                    perf::finish(window.app_handle(), PALETTE);
                }
            })
            .build();

    match built {
        Ok(window) => {
            perf::mark(app, PALETTE, "window-built");
            // Perdeu o foco → destrói (comportamento de launcher).
            let handle = app.clone();
            window.on_window_event(move |event| {
                #[cfg(debug_assertions)]
                eprintln!("[palette] {event:?}");
                match event {
                    WindowEvent::Focused(true) => {
                        armed.store(true, Ordering::SeqCst);
                    }
                    WindowEvent::Focused(false) if armed.load(Ordering::SeqCst) => {
                        if let Some(w) = handle.get_webview_window(PALETTE) {
                            let _ = w.close();
                        }
                    }
                    WindowEvent::Destroyed => on_destroyed(&handle, PALETTE),
                    _ => {}
                }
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
    fn open_target_accepts_equals_form() {
        assert_eq!(
            open_target(&args(&[
                "ocs-tools.exe",
                "--remote-debugging-port=0",
                "--open=palette"
            ])),
            Some("palette")
        );
    }

    #[test]
    fn open_target_none_without_flag_or_value() {
        assert_eq!(open_target(&args(&["ocs-tools.exe"])), None);
        assert_eq!(open_target(&args(&["ocs-tools.exe", "--open"])), None);
    }
}
