//! Criação e destruição lazy de janelas (ADR 0002).
//! Nenhuma janela existe em idle; fechar = destruir a webview.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use tauri::{
    webview::PageLoadEvent, window::Color, AppHandle, Manager, Monitor, PhysicalPosition,
    PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

use super::{
    perf,
    registry::{CommandSpec, Mode, Registry, Source, Tool},
    settings::{self, SettingsState},
};
use crate::{
    api::{
        self,
        screen::{Capture, Captures},
    },
    platform,
    tools::{drop, note, pin::Pins, receive, share},
};

pub const PALETTE: &str = "palette";
const TOOL_PREFIX: &str = "tool:";
/// `--bg` de `ui/shared/theme.css`: a moldura nasce com a cor do tema.
const DARK_BACKGROUND: Color = Color(0x1b, 0x1c, 0x1f, 0xff);
const LIGHT_BACKGROUND: Color = Color(0xf7, 0xf7, 0xf8, 0xff);
/// Alvo do `--open` que abre a paleta com a dica de boas-vindas.
const WELCOME: &str = "welcome";

/// Toda janela nasce aqui. Na build `e2e`, repassa `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`
/// (onde o msedgedriver põe `--remote-debugging-port`): os args padrão do wry
/// substituem a variável, e sem isso o driver não conecta em máquina limpa (CI).
fn new_window<'a>(
    app: &'a AppHandle,
    label: impl Into<String>,
    url: WebviewUrl,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    let builder = WebviewWindowBuilder::new(app, label, url);
    #[cfg(feature = "e2e")]
    let builder = match std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS") {
        Ok(extra) if !extra.is_empty() => builder.additional_browser_args(&format!(
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection {extra}"
        )),
        _ => builder,
    };
    builder
}

/// Tema forçado (`None` = segue o Windows) e a cor de fundo correspondente.
/// O tema vale para a moldura e para o `prefers-color-scheme` do WebView2.
fn theme(app: &AppHandle) -> (Option<tauri::Theme>, Color) {
    let (forced, dark) = match app.state::<SettingsState>().get().theme {
        settings::Theme::System => (None, platform::system_prefers_dark()),
        settings::Theme::Light => (Some(tauri::Theme::Light), false),
        settings::Theme::Dark => (Some(tauri::Theme::Dark), true),
    };
    (
        forced,
        if dark {
            DARK_BACKGROUND
        } else {
            LIGHT_BACKGROUND
        },
    )
}

/// Aplica o tema atual às janelas abertas (troca pela tray).
pub fn apply_theme(app: &AppHandle) {
    let (forced, _) = theme(app);
    for window in app.webview_windows().values() {
        let _ = window.set_theme(forced);
    }
}

/// Label da janela de uma ferramenta. `.` não é permitido em labels; `_` não
/// existe em ids de ferramenta (ver `registry::is_slug`), então a troca é reversível.
pub fn tool_label(tool_id: &str) -> String {
    format!("{TOOL_PREFIX}{}", tool_id.replace('.', "_"))
}

/// Aceita sufixo de instância (`tool:dev_ocs_pin:3`): várias janelas da mesma ferramenta.
pub fn tool_id_from_label(label: &str) -> Option<String> {
    let rest = label.strip_prefix(TOOL_PREFIX)?;
    let id = rest.split(':').next().unwrap_or(rest);
    Some(id.replace('_', "."))
}

/// Trata `--open <alvo>` da linha de comando (primeira execução ou repassado
/// pelo single-instance). Segunda execução sem argumento abre a paleta.
pub fn handle_args(app: &AppHandle, argv: &[String], second_instance: bool) {
    match open_target(argv) {
        Some(PALETTE) => open_palette(app),
        Some(WELCOME) => open_palette_with(app, true),
        Some(tool_id) => {
            if let Err(err) = open_tool_by_id(app, tool_id) {
                eprintln!("--open {tool_id}: {err}");
            }
        }
        None if second_instance => open_palette(app),
        // Primeira execução: mostra onde o app mora e qual é o atalho, uma vez.
        None if !app.state::<SettingsState>().get().onboarded => open_palette_with(app, true),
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
    open_palette_with(app, false);
}

fn open_palette_with(app: &AppHandle, welcome: bool) {
    if welcome {
        if let Err(err) = app.state::<SettingsState>().update(|s| s.onboarded = true) {
            eprintln!("settings: {err}");
        }
    }
    if let Some(window) = app.get_webview_window(PALETTE) {
        let _ = window.set_focus();
        return;
    }

    perf::start(PALETTE);
    // Nasce visível com o fundo escuro do tema: a moldura aparece em ~6 ms e o
    // conteúdo chega quando o WebView2 termina de subir (~300 ms, ADR 0007).
    // O blur só fecha depois do primeiro foco, para ignorar eventos da criação.
    let armed = Arc::new(AtomicBool::new(false));
    let (forced_theme, background) = theme(app);
    // Boas-vindas: a paleta recebe o atalho atual ("" = sem atalho).
    let welcome_script = if welcome {
        format!(
            "window.__OCS_WELCOME__ = {};",
            serde_json::Value::from(super::hotkeys::palette_hotkey().unwrap_or_default())
        )
    } else {
        String::new()
    };
    let built = new_window(app, PALETTE, WebviewUrl::App("palette/index.html".into()))
        .title("OCS Tools")
        .inner_size(640.0, 400.0)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .center()
        .theme(forced_theme)
        .background_color(background)
        .initialization_script(&welcome_script)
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
            // Sem fade: ao abrir um overlay ela precisa sumir antes da captura.
            platform::disable_transitions(&window);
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
                    WindowEvent::Destroyed => {
                        // Fechou no meio da edição de atalho: religa os globais.
                        super::hotkeys::set_capturing(&handle, false);
                        on_destroyed(&handle, PALETTE);
                    }
                    _ => {}
                }
            });
        }
        Err(err) => eprintln!("falha ao abrir a paleta: {err}"),
    }
}

/// `--open <tool-id>` abre o primeiro comando com janela ou overlay;
/// `--open <tool-id>/<command-id>` roda um comando específico (inclusive no-view de plugin).
fn open_tool_by_id(app: &AppHandle, target: &str) -> Result<(), String> {
    let registry = app.state::<Registry>();
    if let Some((tool_id, command_id)) = target.split_once('/') {
        let (tool, cmd) = registry
            .find(tool_id, command_id)
            .ok_or("comando desconhecido")?;
        return launch(app, &tool, &cmd);
    }
    let tool = registry.tool(target).ok_or("ferramenta desconhecida")?;
    let cmd = tool
        .manifest
        .commands
        .iter()
        .find(|c| matches!(c.mode, Mode::View | Mode::Overlay))
        .ok_or("ferramenta sem comando com janela")?;
    launch(app, &tool, cmd)
}

/// Executa um comando de ferramenta (paleta, atalho global ou `--open`).
pub fn launch(app: &AppHandle, tool: &Tool, cmd: &CommandSpec) -> Result<(), String> {
    match cmd.mode {
        Mode::View => open_tool(app, tool, cmd),
        Mode::Overlay => open_overlay(app, tool, cmd),
        Mode::NoView if tool.is_plugin() => run_hidden(app, tool, cmd),
        Mode::NoView => Err(format!(
            "modo no-view de '{}/{}' só existe para plugins",
            tool.manifest.id, cmd.id
        )),
    }
}

/// Página da ferramenta: nativa em `ui/tools/<slug>/`, plugin no protocolo
/// `plugin://` (origem própria) com `?command=<id>`.
fn tool_url(tool: &Tool, cmd: &CommandSpec) -> Result<WebviewUrl, String> {
    match &tool.source {
        Source::Builtin => {
            let slug = tool.manifest.id.rsplit('.').next().unwrap_or_default();
            Ok(WebviewUrl::App(format!("tools/{slug}/index.html").into()))
        }
        Source::Plugin(_) => {
            let url = format!(
                "{}://localhost/{}/index.html?command={}",
                crate::plugins::protocol::SCHEME,
                tool.manifest.id,
                cmd.id
            );
            Ok(WebviewUrl::CustomProtocol(
                url.parse().map_err(|e| format!("url inválida: {e}"))?,
            ))
        }
    }
}

/// Plugin `no-view`: webview invisível que roda o comando e chama `ocs.done()`.
/// Rede de segurança: fecha sozinha depois de 30 s (thread só durante a execução).
fn run_hidden(app: &AppHandle, tool: &Tool, cmd: &CommandSpec) -> Result<(), String> {
    let label = format!("{}:run", tool_label(&tool.manifest.id));
    if app.get_webview_window(&label).is_some() {
        return Ok(());
    }
    let window = new_window(app, &label, tool_url(tool, cmd)?)
        .title(&tool.manifest.name)
        .theme(theme(app).0)
        .visible(false)
        .skip_taskbar(true)
        .build()
        .map_err(|e| format!("falha ao rodar '{}': {e}", cmd.title))?;
    let handle = app.clone();
    let event_label = label.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            on_destroyed(&handle, &event_label);
        }
    });
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(NO_VIEW_TIMEOUT);
        if let Some(w) = handle.get_webview_window(&label) {
            eprintln!("{label}: no-view passou de {NO_VIEW_TIMEOUT:?}, fechando");
            let _ = w.close();
        }
    });
    Ok(())
}

const NO_VIEW_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Janela de uma ferramenta nativa: `ui/tools/<último segmento do id>/index.html`.
/// Uma por ferramenta; criada sob demanda e destruída ao fechar (ADR 0002).
pub fn open_tool(app: &AppHandle, tool: &Tool, cmd: &CommandSpec) -> Result<(), String> {
    let label = tool_label(&tool.manifest.id);
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.set_focus();
        return Ok(());
    }
    let size = cmd.window.ok_or("comando sem 'window' no manifest")?;
    let url = tool_url(tool, cmd)?;

    let (forced_theme, background) = theme(app);
    let mut builder = new_window(app, &label, url)
        .title(&tool.manifest.name)
        .theme(forced_theme)
        .inner_size(size.width, size.height)
        .min_inner_size(size.width.min(480.0), size.height.min(320.0))
        .center()
        .background_color(background)
        .focused(true);
    // Plugin recebe arquivos arrastados como `File` no JS (drag-drop HTML), só
    // o conteúdo e nunca o caminho; as nativas usam o evento nativo (caminhos).
    if tool.is_plugin() {
        builder = builder.disable_drag_drop_handler();
    }
    let window = builder
        .build()
        .map_err(|e| format!("falha ao abrir '{}': {e}", tool.manifest.name))?;

    let is_drop = tool.manifest.id == drop::TOOL_ID;
    // A prateleira flutua sobre os outros apps: é de lá que se arrasta.
    // A nota também: é um post-it, fica por cima até o usuário soltar o pino.
    if is_drop || tool.manifest.id == note::TOOL_ID {
        let _ = window.set_always_on_top(true);
    }
    let handle = app.clone();
    let is_share = tool.manifest.id == share::TOOL_ID;
    let is_receive = tool.manifest.id == receive::TOOL_ID;
    window.on_window_event(move |event| match event {
        // Drag-drop nativo: os caminhos vêm do SO, nunca do JS.
        WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) if is_share => {
            share::on_drop(&handle, paths.clone());
        }
        WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) if is_drop => {
            drop::on_drop(&handle, paths.clone());
        }
        WindowEvent::Destroyed => {
            if is_share {
                handle.state::<share::Share>().stop();
            }
            if is_receive {
                handle.state::<receive::Receive>().stop();
            }
            if is_drop {
                handle.state::<drop::Shelf>().clear();
            }
            on_destroyed(&handle, &label);
        }
        _ => {}
    });
    Ok(())
}

/// Janela sem moldura, invisível, posicionada e dimensionada em pixels físicos.
/// O JS mostra a janela (`showSelf`) depois de desenhar a imagem: nada de flash.
fn hidden_popup(
    app: &AppHandle,
    label: &str,
    url: WebviewUrl,
    title: &str,
    position: (i32, i32),
    size: (u32, u32),
    transparent: bool,
) -> Result<WebviewWindow, String> {
    let (forced_theme, background) = theme(app);
    let window = new_window(app, label, url)
        .title(title)
        .theme(forced_theme)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .transparent(transparent)
        .background_color(if transparent {
            Color(0, 0, 0, 0)
        } else {
            background
        })
        .visible(false)
        .build()
        .map_err(|e| format!("falha ao abrir '{title}': {e}"))?;
    platform::disable_transitions(&window);
    // Posição antes do tamanho: ao mudar de monitor o fator de escala muda.
    let _ = window.set_position(PhysicalPosition::new(position.0, position.1));
    let _ = window.set_size(PhysicalSize::new(size.0, size.1));
    Ok(window)
}

fn monitor_under_cursor(app: &AppHandle) -> Result<Monitor, String> {
    let cursor = app.cursor_position().map_err(|e| e.to_string())?;
    app.monitor_from_point(cursor.x, cursor.y)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten())
        .ok_or_else(|| "nenhum monitor encontrado".into())
}

/// Overlay de tela cheia sobre o monitor do cursor, com o frame congelado
/// capturado antes de a janela existir. Um overlay por vez; o frame é liberado
/// quando a janela é destruída (ADR 0009).
pub fn open_overlay(app: &AppHandle, tool: &Tool, cmd: &CommandSpec) -> Result<(), String> {
    api::check(&tool.manifest, "screen:capture")?;
    let captures = app.state::<Captures>();
    if !captures.is_empty() {
        return Ok(());
    }
    let label = tool_label(&tool.manifest.id);
    hide_palette_before_capture(app);
    let monitor = monitor_under_cursor(app)?;
    let (pos, size) = (*monitor.position(), *monitor.size());
    let frame = platform::capture_screen(pos.x, pos.y, size.width, size.height)
        .map_err(|e| format!("falha ao capturar a tela: {e}"))?;
    captures.insert(
        label.clone(),
        Capture {
            origin: (pos.x, pos.y),
            frame,
        },
    );

    let window = hidden_popup(
        app,
        &label,
        tool_url(tool, cmd)?,
        &tool.manifest.name,
        (pos.x, pos.y),
        (size.width, size.height),
        false,
    )
    .inspect_err(|_| captures.remove(&label))?;

    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            handle.state::<Captures>().remove(&label);
            on_destroyed(&handle, &label);
        }
    });
    Ok(())
}

/// A paleta aberta apareceria (meio apagada, no meio do fade) no frame. Ela
/// nasce sem animação do DWM, então esconder é imediato; a espera cobre o
/// próximo quadro do compositor. Vale para paleta e atalho global.
fn hide_palette_before_capture(app: &AppHandle) {
    if let Some(palette) = app.get_webview_window(PALETTE) {
        let _ = palette.hide();
        let _ = palette.close();
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Janela flutuante de um pin, exatamente sobre a área recortada.
pub fn open_pin(
    app: &AppHandle,
    label: &str,
    position: (i32, i32),
    size: (u32, u32),
) -> Result<(), String> {
    let window = hidden_popup(
        app,
        label,
        WebviewUrl::App("tools/pin/view.html".into()),
        "Pin",
        position,
        size,
        true,
    )?;
    let handle = app.clone();
    let label = label.to_string();
    window.on_window_event(move |event| {
        if let WindowEvent::Destroyed = event {
            handle.state::<Pins>().remove(&label);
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
        assert_eq!(
            super::tool_id_from_label("tool:dev_ocs_pin:3").as_deref(),
            Some("dev.ocs.pin")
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
