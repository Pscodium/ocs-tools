//! Registro de ferramentas. Nativas e plugins usam o mesmo `manifest.json`
//! (ADR 0003): as nativas vêm embutidas no binário, os plugins (etapa 7) do disco.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Permissões conhecidas da Core API (CLAUDE.md → Sistema de plugins).
pub const KNOWN_PERMISSIONS: &[&str] = &[
    "clipboard:read",
    "clipboard:write",
    "notification",
    "screen:capture",
    "fs:read",
    "fs:write",
    "shell:open",
    "process:list",
    "process:kill",
    "net:local-server",
    "storage",
    "window",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub min_app_version: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    pub commands: Vec<CommandSpec>,
    #[serde(default)]
    pub hotkeys: Vec<HotkeySpec>,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandSpec {
    pub id: String,
    pub title: String,
    pub mode: Mode,
    #[serde(default)]
    pub window: Option<WindowSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    View,
    NoView,
    Overlay,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowSpec {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HotkeySpec {
    pub command: String,
    #[serde(default)]
    pub default: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ManifestError {
    Parse(String),
    InvalidId(String),
    EmptyField(&'static str),
    NoCommands,
    InvalidCommandId(String),
    DuplicateCommand(String),
    ViewWithoutWindow(String),
    InvalidWindow(String),
    HotkeyUnknownCommand(String),
    UnknownPermission(String),
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(e) => write!(f, "manifest inválido: {e}"),
            Self::InvalidId(id) => write!(
                f,
                "id inválido '{id}' (use domínio reverso: dev.autor.nome)"
            ),
            Self::EmptyField(field) => write!(f, "campo '{field}' vazio"),
            Self::NoCommands => write!(f, "manifest sem comandos"),
            Self::InvalidCommandId(id) => write!(f, "id de comando inválido '{id}'"),
            Self::DuplicateCommand(id) => write!(f, "comando duplicado '{id}'"),
            Self::ViewWithoutWindow(id) => write!(f, "comando '{id}' (view) sem 'window'"),
            Self::InvalidWindow(id) => write!(f, "comando '{id}': tamanho de janela inválido"),
            Self::HotkeyUnknownCommand(id) => {
                write!(f, "hotkey aponta para comando inexistente '{id}'")
            }
            Self::UnknownPermission(p) => write!(f, "permissão desconhecida '{p}'"),
        }
    }
}

/// `[a-z0-9-]+`, sem começar/terminar com hífen.
fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl Manifest {
    pub fn parse(json: &str) -> Result<Self, ManifestError> {
        let manifest: Self =
            serde_json::from_str(json).map_err(|e| ManifestError::Parse(e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), ManifestError> {
        let segments: Vec<&str> = self.id.split('.').collect();
        if segments.len() < 2 || !segments.iter().all(|s| is_slug(s)) {
            return Err(ManifestError::InvalidId(self.id.clone()));
        }
        if self.name.trim().is_empty() {
            return Err(ManifestError::EmptyField("name"));
        }
        if self.version.trim().is_empty() {
            return Err(ManifestError::EmptyField("version"));
        }
        if self.commands.is_empty() {
            return Err(ManifestError::NoCommands);
        }

        let mut seen = HashSet::new();
        for cmd in &self.commands {
            if !is_slug(&cmd.id) {
                return Err(ManifestError::InvalidCommandId(cmd.id.clone()));
            }
            if !seen.insert(cmd.id.as_str()) {
                return Err(ManifestError::DuplicateCommand(cmd.id.clone()));
            }
            if cmd.title.trim().is_empty() {
                return Err(ManifestError::EmptyField("commands[].title"));
            }
            match (cmd.mode, cmd.window) {
                (Mode::View, None) => return Err(ManifestError::ViewWithoutWindow(cmd.id.clone())),
                (_, Some(w)) if !(w.width >= 100.0 && w.height >= 100.0) => {
                    return Err(ManifestError::InvalidWindow(cmd.id.clone()))
                }
                _ => {}
            }
        }

        if let Some(hk) = self
            .hotkeys
            .iter()
            .find(|h| !seen.contains(h.command.as_str()))
        {
            return Err(ManifestError::HotkeyUnknownCommand(hk.command.clone()));
        }
        if let Some(p) = self
            .permissions
            .iter()
            .find(|p| !KNOWN_PERMISSIONS.contains(&p.as_str()))
        {
            return Err(ManifestError::UnknownPermission(p.clone()));
        }
        Ok(())
    }
}

/// Ferramenta registrada. Na etapa 7 ganha a origem (nativa ou plugin em disco).
#[derive(Debug, Clone)]
pub struct Tool {
    pub manifest: Manifest,
}

/// Item que a paleta lista: um comando de uma ferramenta.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaletteEntry {
    pub tool_id: String,
    pub command_id: String,
    pub title: String,
    pub subtitle: String,
    pub mode: Mode,
    /// Atalho global em uso (preenchido pela paleta a partir do registro de atalhos).
    pub hotkey: Option<String>,
    /// Comandos com janela/overlay aceitam atalho; `no-view` do core não.
    pub hotkey_editable: bool,
}

/// Dado estático, montado uma vez no start (custo em idle: só a memória das structs).
#[derive(Debug, Default)]
pub struct Registry {
    tools: Vec<Tool>,
}

/// Manifests das ferramentas nativas, embutidos no binário.
const BUILTIN_MANIFESTS: &[&str] = &[
    include_str!("../../manifests/core.json"),
    include_str!("../../manifests/ports.json"),
    include_str!("../../manifests/pick.json"),
    include_str!("../../manifests/pin.json"),
    include_str!("../../manifests/share.json"),
    include_str!("../../manifests/ruler.json"),
];

impl Registry {
    pub fn builtin() -> Result<Self, ManifestError> {
        let mut registry = Self::default();
        for json in BUILTIN_MANIFESTS {
            registry.add(Manifest::parse(json)?)?;
        }
        Ok(registry)
    }

    pub fn add(&mut self, manifest: Manifest) -> Result<(), ManifestError> {
        if self.tools.iter().any(|t| t.manifest.id == manifest.id) {
            return Err(ManifestError::InvalidId(format!(
                "{} (já registrado)",
                manifest.id
            )));
        }
        self.tools.push(Tool { manifest });
        Ok(())
    }

    pub fn tool(&self, tool_id: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| t.manifest.id == tool_id)
    }

    pub fn find(&self, tool_id: &str, command_id: &str) -> Option<(&Tool, &CommandSpec)> {
        let tool = self.tool(tool_id)?;
        let cmd = tool.manifest.commands.iter().find(|c| c.id == command_id)?;
        Some((tool, cmd))
    }

    /// Atalhos declarados nos manifests, com o id da ferramenta.
    pub fn hotkeys(&self) -> impl Iterator<Item = (&str, &HotkeySpec)> {
        self.tools.iter().flat_map(|t| {
            t.manifest
                .hotkeys
                .iter()
                .map(move |h| (t.manifest.id.as_str(), h))
        })
    }

    pub fn entries(&self) -> Vec<PaletteEntry> {
        self.tools
            .iter()
            .flat_map(|tool| {
                tool.manifest.commands.iter().map(move |cmd| PaletteEntry {
                    tool_id: tool.manifest.id.clone(),
                    command_id: cmd.id.clone(),
                    title: cmd.title.clone(),
                    subtitle: tool.manifest.name.clone(),
                    mode: cmd.mode,
                    hotkey: None,
                    hotkey_editable: cmd.mode != Mode::NoView,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> Manifest {
        Manifest::parse(
            r#"{
                "id": "dev.ocs.uuid",
                "name": "UUID Generator",
                "version": "1.0.0",
                "commands": [
                    { "id": "generate", "title": "Gerar UUID", "mode": "no-view" },
                    { "id": "open", "title": "UUID", "mode": "view", "window": { "width": 420, "height": 300 } }
                ],
                "hotkeys": [{ "command": "generate", "default": null }],
                "permissions": ["clipboard:write", "notification"]
            }"#,
        )
        .unwrap()
    }

    fn invalid(change: impl FnOnce(&mut Manifest)) -> ManifestError {
        let mut m = manifest();
        change(&mut m);
        m.validate().unwrap_err()
    }

    #[test]
    fn example_manifest_from_docs_is_valid() {
        let m = manifest();
        assert_eq!(m.commands.len(), 2);
        assert_eq!(m.commands[0].mode, Mode::NoView);
    }

    #[test]
    fn rejects_bad_ids() {
        for id in [
            "uuid",
            "Dev.ocs.uuid",
            "dev..uuid",
            "dev.ocs.-uuid",
            "dev.ocs.u_id",
        ] {
            assert!(
                matches!(invalid(|m| m.id = id.into()), ManifestError::InvalidId(_)),
                "{id}"
            );
        }
    }

    #[test]
    fn rejects_empty_and_duplicate_commands() {
        assert_eq!(invalid(|m| m.commands.clear()), ManifestError::NoCommands);
        assert_eq!(
            invalid(|m| m.commands[1].id = "generate".into()),
            ManifestError::DuplicateCommand("generate".into())
        );
        assert!(matches!(
            invalid(|m| m.commands[0].id = "Gerar".into()),
            ManifestError::InvalidCommandId(_)
        ));
    }

    #[test]
    fn view_requires_sane_window() {
        assert!(matches!(
            invalid(|m| m.commands[1].window = None),
            ManifestError::ViewWithoutWindow(_)
        ));
        assert!(matches!(
            invalid(|m| m.commands[1].window = Some(WindowSpec {
                width: 0.0,
                height: 300.0
            })),
            ManifestError::InvalidWindow(_)
        ));
    }

    #[test]
    fn rejects_unknown_hotkey_command_and_permission() {
        assert!(matches!(
            invalid(|m| m.hotkeys[0].command = "nope".into()),
            ManifestError::HotkeyUnknownCommand(_)
        ));
        assert_eq!(
            invalid(|m| m.permissions.push("root".into())),
            ManifestError::UnknownPermission("root".into())
        );
    }

    #[test]
    fn parse_error_is_reported() {
        assert!(matches!(Manifest::parse("{"), Err(ManifestError::Parse(_))));
    }

    #[test]
    fn builtin_registry_loads_and_lists_entries() {
        let reg = Registry::builtin().unwrap();
        let entries = reg.entries();
        assert!(!entries.is_empty());
        assert!(entries
            .iter()
            .all(|e| reg.find(&e.tool_id, &e.command_id).is_some()));
    }

    #[test]
    fn duplicate_tool_rejected() {
        let mut reg = Registry::default();
        reg.add(manifest()).unwrap();
        assert!(reg.add(manifest()).is_err());
    }
}
