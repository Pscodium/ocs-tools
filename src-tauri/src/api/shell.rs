//! Core API: abrir URL no app padrão (`shell:open`). Só http(s) e mailto:
//! nada de caminhos locais ou executáveis.

use tauri::WebviewWindow;

use crate::{api, platform};

pub fn validate_url(url: &str) -> Result<(), String> {
    let lower = url.trim().to_ascii_lowercase();
    let allowed = ["http://", "https://", "mailto:"]
        .iter()
        .any(|p| lower.starts_with(p));
    if allowed && url.len() <= 2048 && !url.chars().any(char::is_control) {
        Ok(())
    } else {
        Err("só links http(s) ou mailto podem ser abertos".into())
    }
}

#[tauri::command]
pub async fn shell_open(window: WebviewWindow, url: String) -> Result<(), String> {
    api::require(&window, "shell:open")?;
    validate_url(&url)?;
    platform::open_url(url.trim()).map_err(|e| format!("não foi possível abrir o link: {e}"))
}

#[cfg(test)]
mod tests {
    use super::validate_url;

    #[test]
    fn only_web_and_mail_links() {
        assert!(validate_url("https://example.com/a?b=1").is_ok());
        assert!(validate_url("mailto:a@b.c").is_ok());
        assert!(validate_url("file:///C:/Windows/notepad.exe").is_err());
        assert!(validate_url("C:\\Windows\\notepad.exe").is_err());
        assert!(validate_url("javascript:alert(1)").is_err());
        assert!(validate_url("https://x.com/\nfoo").is_err());
    }
}
