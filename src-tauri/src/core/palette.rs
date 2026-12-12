//! Comandos Tauri da paleta. Só a janela da paleta pode chamá-los: checado na
//! capability (`capabilities/palette.json`) e de novo aqui, pelo label da janela.

use tauri::{AppHandle, Manager, State, WebviewWindow};

use super::{
    registry::{Mode, PaletteEntry, Registry},
    settings::SettingsState,
    updater, windows,
};

const CORE_TOOL: &str = "dev.ocs.core";

fn ensure_palette(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == windows::PALETTE {
        Ok(())
    } else {
        Err("comando restrito à paleta".into())
    }
}

#[tauri::command]
pub fn registry_list(
    window: WebviewWindow,
    registry: State<'_, Registry>,
) -> Result<Vec<PaletteEntry>, String> {
    ensure_palette(&window)?;
    Ok(registry.entries())
}

/// Executa um comando escolhido na paleta. A paleta é destruída antes (fluxo do CLAUDE.md).
/// Async de propósito: criar uma webview dentro de um comando síncrono trava no
/// Windows (o comando roda na thread principal, que a criação da webview espera).
#[tauri::command]
pub async fn run_command(
    app: AppHandle,
    window: WebviewWindow,
    registry: State<'_, Registry>,
    tool_id: String,
    command_id: String,
) -> Result<(), String> {
    ensure_palette(&window)?;
    let (tool, cmd) = registry
        .find(&tool_id, &command_id)
        .ok_or_else(|| format!("comando desconhecido: {tool_id}/{command_id}"))?;

    if tool_id == CORE_TOOL {
        let result = run_core(&app, &command_id);
        let _ = window.close();
        return result;
    }
    if cmd.mode == Mode::Overlay {
        // O overlay captura a tela: a paleta precisa sumir antes, inclusive a
        // animação de saída do DWM, senão aparece congelada no frame.
        let _ = window.close();
        std::thread::sleep(PALETTE_FADE);
        return windows::launch(&app, tool, cmd);
    }
    // A janela abre antes da paleta fechar: assim a paleta não é a
    // "última janela" e o trim de memória não roda no meio da abertura.
    let result = windows::launch(&app, tool, cmd);
    let _ = window.close();
    result
}

/// Tempo para a paleta sair da tela antes de uma captura.
const PALETTE_FADE: std::time::Duration = std::time::Duration::from_millis(150);

fn run_core(app: &AppHandle, command_id: &str) -> Result<(), String> {
    match command_id {
        "check-updates" => updater::check_now(app),
        "open-settings-file" => {
            let state = app.state::<SettingsState>();
            crate::platform::reveal_in_file_manager(state.path()).map_err(|e| e.to_string())?;
        }
        "quit" => app.exit(0),
        other => return Err(format!("comando do core desconhecido: {other}")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Todo comando do manifest do core precisa ter implementação em `run_core`.
    #[test]
    fn every_core_manifest_command_is_handled() {
        let src = include_str!("palette.rs");
        let reg = Registry::builtin().unwrap();
        for entry in reg.entries().iter().filter(|e| e.tool_id == CORE_TOOL) {
            assert!(
                src.contains(&format!("\"{}\" =>", entry.command_id)),
                "{}",
                entry.command_id
            );
        }
    }
}
