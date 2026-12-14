//! Atualização via GitHub Releases (`latest.json`). Checa uma vez ~30 s após
//! o start e quando o usuário pede pela tray. Nada de checagem periódica.

use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

const STARTUP_DELAY: Duration = Duration::from_secs(30);
const MAX_NOTES_CHARS: usize = 1200;

static CHECKING: AtomicBool = AtomicBool::new(false);

type BoxError = Box<dyn std::error::Error>;

/// Thread de vida curta: dorme 30 s, checa uma vez e termina.
pub fn schedule_startup_check(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("updater-startup".into())
        .spawn(move || {
            std::thread::sleep(STARTUP_DELAY);
            check(&app, false);
        });
}

/// Checagem manual (menu da tray): sempre dá retorno ao usuário.
pub fn check_now(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("updater-manual".into())
        .spawn(move || check(&app, true));
}

/// Bloqueante (diálogos nativos + download): nunca chamar na thread principal.
fn check(app: &AppHandle, manual: bool) {
    if CHECKING.swap(true, Ordering::SeqCst) {
        return;
    }
    let result = tauri::async_runtime::block_on(run(app, manual));
    CHECKING.store(false, Ordering::SeqCst);

    if let Err(err) = result {
        eprintln!("updater: {err}");
        if manual {
            app.dialog()
                .message(format!("Não foi possível procurar atualizações.\n\n{err}"))
                .title("OCS Tools")
                .kind(MessageDialogKind::Error)
                .blocking_show();
        }
    }

    // HTTP/TLS deixam ~9 MB residentes; devolve ao SO se nada estiver aberto (ADR 0004).
    if app.webview_windows().is_empty() {
        crate::platform::trim_memory();
    }
}

async fn run(app: &AppHandle, manual: bool) -> Result<(), BoxError> {
    let Some(update) = app.updater()?.check().await? else {
        if manual {
            app.dialog()
                .message(format!(
                    "Você já está na versão mais recente (v{}).",
                    app.package_info().version
                ))
                .title("OCS Tools")
                .kind(MessageDialogKind::Info)
                .blocking_show();
        }
        return Ok(());
    };

    let notes = update
        .body
        .as_deref()
        .map(|body| truncate_notes(&plain_notes(body)))
        .unwrap_or_default();
    let accepted = app
        .dialog()
        .message(format!(
            "OCS Tools v{} está disponível (atual: v{}).\n\n{notes}",
            update.version, update.current_version
        ))
        .title("Atualização disponível")
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Atualizar e reiniciar".into(),
            "Depois".into(),
        ))
        .blocking_show();
    if !accepted {
        return Ok(());
    }

    // No Windows o instalador NSIS (modo passivo) fecha o app sozinho.
    update.download_and_install(|_, _| {}, || {}).await?;
    app.restart();
}

/// O diálogo nativo é texto puro: o markdown do CHANGELOG vira texto legível
/// (`### Alterado` → `Alterado:`, `- item` → `• item`, sem `**`, `` ` `` e links).
fn plain_notes(markdown: &str) -> String {
    markdown
        .lines()
        .map(|line| {
            let line = line.trim_end();
            let trimmed = line.trim_start();
            if let Some(title) = trimmed.strip_prefix('#') {
                format!("{}:", strip_inline(title.trim_start_matches('#').trim()))
            } else if let Some(item) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
            {
                let indent = &line[..line.len() - trimmed.len()];
                format!("{indent}• {}", strip_inline(item))
            } else {
                strip_inline(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Tira `**`, `__`, `` ` `` e troca `[texto](url)` por `texto`.
fn strip_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('[') {
        let after = &rest[start + 1..];
        match after
            .find("](")
            .and_then(|mid| after[mid + 2..].find(')').map(|end| (mid, mid + 2 + end)))
        {
            Some((mid, end)) => {
                out.push_str(&rest[..start]);
                out.push_str(&after[..mid]);
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[..=start]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.replace("**", "").replace("__", "").replace('`', "")
}

fn truncate_notes(notes: &str) -> String {
    let notes = notes.trim();
    if notes.chars().count() <= MAX_NOTES_CHARS {
        return notes.to_string();
    }
    let cut: String = notes.chars().take(MAX_NOTES_CHARS).collect();
    format!("{cut}…\n\n(changelog completo na página da release)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_notes_untouched() {
        assert_eq!(
            truncate_notes("  ### Corrigido\n- algo  "),
            "### Corrigido\n- algo"
        );
    }

    #[test]
    fn markdown_becomes_plain_text() {
        let md = "### Alterado\n- Releases **mais leves**: `catalog.json` e [docs](https://x.y/z).\n  - sub\n\nTexto";
        assert_eq!(
            plain_notes(md),
            "Alterado:\n• Releases mais leves: catalog.json e docs.\n  • sub\n\nTexto"
        );
    }

    #[test]
    fn long_notes_truncated_on_char_boundary() {
        let long = "é".repeat(MAX_NOTES_CHARS + 10);
        let out = truncate_notes(&long);
        assert!(out.starts_with(&"é".repeat(MAX_NOTES_CHARS)));
        assert!(out.contains("changelog completo"));
    }
}
