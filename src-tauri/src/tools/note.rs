//! ocs-note: um post-it flutuante. O texto mora num único arquivo
//! (`app_data/notes/nota.md`); o JS nunca passa caminhos. Nada fica vivo
//! depois que a janela fecha: a gravação é síncrona, por chamada.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::{api, platform};

pub const TOOL_ID: &str = "dev.ocs.note";
const FILE_NAME: &str = "nota.md";
/// Uma nota rápida não passa disso; protege o disco de um paste acidental enorme.
const MAX_BYTES: usize = 1024 * 1024;

fn require(window: &WebviewWindow) -> Result<(), String> {
    if api::require(window, "fs:write")? != TOOL_ID {
        return Err("comando restrito ao ocs-note".into());
    }
    Ok(())
}

fn notes_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("notes"))
}

fn load(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

/// Grava em `.tmp` e renomeia: fechar no meio não corrompe a nota.
fn save(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("md.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

#[tauri::command]
pub async fn note_load(app: AppHandle, window: WebviewWindow) -> Result<String, String> {
    require(&window)?;
    load(&notes_dir(&app)?.join(FILE_NAME)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn note_save(app: AppHandle, window: WebviewWindow, text: String) -> Result<(), String> {
    require(&window)?;
    if text.len() > MAX_BYTES {
        return Err("a nota passou de 1 MB".into());
    }
    save(&notes_dir(&app)?.join(FILE_NAME), &text).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn note_open_folder(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    require(&window)?;
    let dir = notes_dir(&app)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    platform::reveal_in_file_manager(&dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_note_is_empty_and_save_roundtrips() {
        let dir = std::env::temp_dir().join(format!("ocs-note-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("sub").join(FILE_NAME);
        assert_eq!(load(&path).unwrap(), "");
        save(&path, "olá\nmundo").unwrap();
        assert_eq!(load(&path).unwrap(), "olá\nmundo");
        save(&path, "").unwrap();
        assert_eq!(load(&path).unwrap(), "");
        assert!(!path.with_extension("md.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
