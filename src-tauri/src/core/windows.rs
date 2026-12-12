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

use super::{
    perf,
    registry::{CommandSpec, Mode, Registry, Tool},
};

pub const PALETTE: &str = "palette";
const TOOL_PREFIX: &str = "tool:";
const BACKGROUND: Color = Color(0x1b, 0x1c, 0x1f, 0xff);

/// Label da janela de uma ferramenta. `.` não é permitido em labels; `_` não
/// existe em ids de ferramenta (ver `registry::is_slug`), então a troca é reversível.
pub fn tool_label(tool_id: &str) -> String {
    format!("{TOOL_PREFIX}{}", tool_id.replace('.', "_"))
}

pub fn tool_id_from_label(label: &str) -> Option<String> {
    label
        .strip_prefix(TOOL_PREFIX)
        .map(|id| id.replace('_', "."))
}

/// Trata `--open <alvo>` da linha de comando (primeira execução ou repassado
/// pelo single-instance). Segunda execução sem argumento abre a paleta.
pub fn handle_args(app: &AppHandle, argv: &[String], second_instance: bool) {
    match open_target(argv) {
        Some(PALETTE) => open_palette(app),
        Some(tool_id) => {
            if let Err(err) = open_tool_by_id(app, tool_id) {
                eprintln!("--open {tool_id}: {err}");
            }
        }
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
            .background_color(BACKGROUND)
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

/// `--open <tool-id>`: abre o primeiro comando com janela da ferramenta.
fn open_tool_by_id(app: &AppHandle, tool_id: &str) -> Result<(), String> {
    let registry = app.state::<Registry>();
    let tool = registry.tool(tool_id).ok_or("ferramenta desconhecida")?;
    let cmd = tool
        .manifest
        .commands
        .iter()
        .find(|c| c.mode == Mode::View)
        .ok_or("ferramenta sem comando com janela")?;
    open_tool(app, tool, cmd)
}

/// Janela de uma ferramenta nativa: `ui/tools/<último segmento do id>/index.html`.
/// Uma por ferramenta; criada sob demanda e destruída ao fechar (ADR 0002).
pub fn open_tool(app: &AppHandle, tool: &Tool, cmd: &CommandSpec) -> Result<(), String> {
    let label = tool_label(&tool.manifest.id);
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.set_focus();
        return Ok(());
    }
    let size = cmd.window.ok_or("comando sem 'window' no manifest")?;
    let slug = tool.manifest.id.rsplit('.').next().unwrap_or_default();
    let url = WebviewUrl::App(format!("tools/{slug}/index.html").into());

    let window = WebviewWindowBuilder::new(app, &label, url)
        .title(&tool.manifest.name)
        .inner_size(size.width, size.height)
        .min_inner_size(480.0, 320.0)
        .center()
        .background_color(BACKGROUND)
        .focused(true)
        .build()
        .map_err(|e| format!("falha ao abrir '{}': {e}", tool.manifest.name))?;

    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            on_destroyed(&handle, &label);
        }
    });
    Ok(())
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
    fn tool_label_roundtrip() {
        let label = super::tool_label("dev.ocs.ports");
        assert_eq!(label, "tool:dev_ocs_ports");
        assert_eq!(
            super::tool_id_from_label(&label).as_deref(),
            Some("dev.ocs.ports")
        );
        assert_eq!(super::tool_id_from_label("palette"), None);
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
