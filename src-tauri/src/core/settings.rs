//! `settings.json` em `app_config_dir`. Lido uma vez no start; escrito só quando muda.

use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager};

pub const FILE_NAME: &str = "settings.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Atalho global da paleta (registrado na etapa 2).
    pub palette_hotkey: String,
    /// Iniciar com o sistema (etapa 1). Desligado por padrão.
    pub autostart: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            palette_hotkey: "Alt+Space".into(),
            autostart: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadOutcome {
    Loaded,
    /// Arquivo não existia: defaults gravados.
    Created,
    /// Arquivo inválido: defaults em memória, arquivo do usuário preservado.
    Invalid(String),
}

/// Lê o arquivo; se não existir, grava os defaults. JSON inválido nunca é sobrescrito.
pub fn load_or_init(path: &Path) -> io::Result<(Settings, LoadOutcome)> {
    match fs::read_to_string(path) {
        Ok(raw) => Ok(match serde_json::from_str(&raw) {
            Ok(settings) => (settings, LoadOutcome::Loaded),
            Err(err) => (Settings::default(), LoadOutcome::Invalid(err.to_string())),
        }),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            let settings = Settings::default();
            save(path, &settings)?;
            Ok((settings, LoadOutcome::Created))
        }
        Err(err) => Err(err),
    }
}

/// Escrita atômica: grava num `.tmp` e renomeia.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(settings).map_err(io::Error::other)?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)
}

/// Estado gerenciado pelo Tauri.
pub struct SettingsState {
    path: PathBuf,
    current: Mutex<Settings>,
}

impl SettingsState {
    pub fn get(&self) -> Settings {
        self.current
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Altera em memória e grava no disco. Se a gravação falhar, a memória
    /// volta ao valor anterior para não divergir do arquivo.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> io::Result<()> {
        let mut guard = self.current.lock().unwrap_or_else(|e| e.into_inner());
        let mut next = guard.clone();
        change(&mut next);
        save(&self.path, &next)?;
        *guard = next;
        Ok(())
    }

    pub fn load(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let path = app.path().app_config_dir()?.join(FILE_NAME);
        let (settings, outcome) = load_or_init(&path)?;
        if let LoadOutcome::Invalid(err) = outcome {
            eprintln!("{}: inválido ({err}); usando padrões", path.display());
        }
        Ok(Self {
            path,
            current: Mutex::new(settings),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_file() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ocs-tools-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        dir.join(FILE_NAME)
    }

    #[test]
    fn missing_file_creates_defaults() {
        let path = temp_file();
        let (s, outcome) = load_or_init(&path).unwrap();
        assert_eq!(s, Settings::default());
        assert_eq!(outcome, LoadOutcome::Created);
        assert!(path.exists());
    }

    #[test]
    fn partial_file_fills_defaults() {
        let path = temp_file();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{ "autostart": true }"#).unwrap();
        let (s, outcome) = load_or_init(&path).unwrap();
        assert_eq!(outcome, LoadOutcome::Loaded);
        assert!(s.autostart);
        assert_eq!(s.palette_hotkey, "Alt+Space");
    }

    #[test]
    fn invalid_file_is_preserved() {
        let path = temp_file();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ quebrado").unwrap();
        let (s, outcome) = load_or_init(&path).unwrap();
        assert_eq!(s, Settings::default());
        assert!(matches!(outcome, LoadOutcome::Invalid(_)));
        assert_eq!(fs::read_to_string(&path).unwrap(), "{ quebrado");
    }

    #[test]
    fn state_update_persists() {
        let path = temp_file();
        let state = SettingsState {
            path: path.clone(),
            current: Mutex::new(Settings::default()),
        };
        state.update(|s| s.autostart = true).unwrap();
        assert!(state.get().autostart);
        assert!(load_or_init(&path).unwrap().0.autostart);
    }

    #[test]
    fn save_then_load_roundtrip() {
        let path = temp_file();
        let s = Settings {
            palette_hotkey: "Ctrl+Space".into(),
            autostart: true,
        };
        save(&path, &s).unwrap();
        assert_eq!(load_or_init(&path).unwrap(), (s, LoadOutcome::Loaded));
    }
}
