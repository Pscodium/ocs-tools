//! `settings.json` em `app_config_dir`. Lido uma vez no start; escrito só quando muda.

use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager};

pub const FILE_NAME: &str = "settings.json";

/// Versão do formato. Subir quando um default gravado precisar ser migrado.
pub const SCHEMA: u32 = 1;

pub const DEFAULT_PALETTE_HOTKEY: &str = "Ctrl+Alt+Space";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Arquivos sem o campo são da v0.1.x (schema 0). O `default` no campo
    /// vence o `Default` da struct: ausente = 0, não `SCHEMA`.
    #[serde(default)]
    pub schema: u32,
    /// Atalho global da paleta.
    pub palette_hotkey: String,
    /// Iniciar com o sistema. Desligado por padrão.
    pub autostart: bool,
    /// Atalhos de ferramentas: `"<tool-id>/<command-id>": "Ctrl+Alt+C"`.
    /// Ausente = padrão do manifest; `""` = desligado.
    pub hotkeys: BTreeMap<String, String>,
    /// Minutos até o share derrubar o servidor sozinho.
    pub share_timeout_minutes: u32,
    /// Tema das janelas: segue o Windows ou fixo.
    pub theme: Theme,
    /// Já viu a dica de boas-vindas. Ausente num arquivo existente = `true`
    /// (quem atualiza já conhece o app); só a instalação nova começa em `false`.
    #[serde(default = "yes")]
    pub onboarded: bool,
    /// Pasta onde o ocs-receive grava. Ausente = Downloads do usuário.
    pub receive_dir: Option<String>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            palette_hotkey: DEFAULT_PALETTE_HOTKEY.into(),
            autostart: false,
            hotkeys: BTreeMap::new(),
            share_timeout_minutes: 10,
            theme: Theme::System,
            onboarded: false,
            receive_dir: None,
        }
    }
}

/// Atualiza arquivos antigos. Retorna `true` se algo mudou (precisa gravar).
fn migrate(settings: &mut Settings) -> bool {
    if settings.schema >= SCHEMA {
        return false;
    }
    // 0 → 1: a v0.1.x gravava "Alt+Space" sem nunca registrar o atalho. Ele conflita
    // com o menu de janela do Windows, então o default virou Ctrl+Alt+Space (ADR 0006).
    if settings.palette_hotkey == "Alt+Space" {
        settings.palette_hotkey = DEFAULT_PALETTE_HOTKEY.into();
    }
    settings.schema = SCHEMA;
    true
}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadOutcome {
    Loaded,
    /// Arquivo antigo atualizado e regravado.
    Migrated,
    /// Arquivo não existia: defaults gravados.
    Created,
    /// Arquivo inválido: defaults em memória, arquivo do usuário preservado.
    Invalid(String),
}

/// Lê o arquivo; se não existir, grava os defaults. JSON inválido nunca é sobrescrito.
pub fn load_or_init(path: &Path) -> io::Result<(Settings, LoadOutcome)> {
    match fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<Settings>(&raw) {
            Ok(mut settings) => {
                if migrate(&mut settings) {
                    save(path, &settings)?;
                    Ok((settings, LoadOutcome::Migrated))
                } else {
                    Ok((settings, LoadOutcome::Loaded))
                }
            }
            Err(err) => Ok((Settings::default(), LoadOutcome::Invalid(err.to_string()))),
        },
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
    pub fn path(&self) -> &Path {
        &self.path
    }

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
        fs::write(&path, r#"{ "schema": 1, "autostart": true }"#).unwrap();
        let (s, outcome) = load_or_init(&path).unwrap();
        assert_eq!(outcome, LoadOutcome::Loaded);
        assert!(s.autostart);
        assert_eq!(s.palette_hotkey, DEFAULT_PALETTE_HOTKEY);
        assert_eq!(s.theme, Theme::System);
        assert!(s.onboarded, "quem atualiza não vê boas-vindas");
    }

    #[test]
    fn fresh_install_is_not_onboarded_and_theme_parses() {
        assert!(!Settings::default().onboarded);
        let s: Settings = serde_json::from_str(r#"{ "theme": "light" }"#).unwrap();
        assert_eq!(s.theme, Theme::Light);
        assert!(serde_json::from_str::<Settings>(r#"{ "theme": "azul" }"#).is_err());
    }

    #[test]
    fn v0_1_file_migrates_old_default_hotkey() {
        let path = temp_file();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{ "paletteHotkey": "Alt+Space", "autostart": true }"#,
        )
        .unwrap();
        let (s, outcome) = load_or_init(&path).unwrap();
        assert_eq!(outcome, LoadOutcome::Migrated);
        assert_eq!(s.palette_hotkey, DEFAULT_PALETTE_HOTKEY);
        assert!(s.autostart);
        assert_eq!(s.schema, SCHEMA);
        // regravado: próxima leitura não migra de novo
        assert_eq!(load_or_init(&path).unwrap().1, LoadOutcome::Loaded);
    }

    #[test]
    fn migration_keeps_custom_hotkey() {
        let path = temp_file();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{ "paletteHotkey": "Super+K" }"#).unwrap();
        let (s, _) = load_or_init(&path).unwrap();
        assert_eq!(s.palette_hotkey, "Super+K");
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
            schema: SCHEMA,
            palette_hotkey: "Ctrl+Space".into(),
            autostart: true,
            hotkeys: BTreeMap::from([("dev.ocs.pick/pick".into(), String::new())]),
            share_timeout_minutes: 5,
            theme: Theme::Dark,
            onboarded: true,
            receive_dir: Some("D:\\recebidos".into()),
        };
        save(&path, &s).unwrap();
        assert_eq!(load_or_init(&path).unwrap(), (s, LoadOutcome::Loaded));
    }
}
