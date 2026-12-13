//! ocs-drop: prateleira flutuante. Arquivos entram por drag-drop nativo e saem
//! por drag nativo do SO (`platform::drag_files`). A lista vive só enquanto a
//! janela existe: guarda caminhos, nunca cópias dos arquivos.

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{api, core::windows, platform};

pub const TOOL_ID: &str = "dev.ocs.drop";
const CHANGED_EVENT: &str = "drop-changed";
/// Limite defensivo: é uma prateleira, não um gerenciador de arquivos.
const MAX_ITEMS: usize = 200;

#[derive(Default)]
pub struct Shelf(Mutex<Vec<PathBuf>>);

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub name: String,
    pub dir: bool,
    pub size: u64,
}

impl Shelf {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<PathBuf>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Acrescenta caminhos que existem, sem repetir (soltar na própria
    /// prateleira devolve os mesmos caminhos). Devolve quantos entraram.
    pub fn add(&self, paths: impl IntoIterator<Item = PathBuf>) -> usize {
        merge(&mut self.lock(), paths, |p| p.exists())
    }

    pub fn clear(&self) {
        let mut items = self.lock();
        items.clear();
        items.shrink_to_fit();
    }

    fn items(&self) -> Vec<Item> {
        self.lock().iter().map(|p| describe(p)).collect()
    }

    fn paths(&self, indices: &[usize]) -> Result<Vec<PathBuf>, String> {
        let items = self.lock();
        indices
            .iter()
            .map(|&i| {
                items
                    .get(i)
                    .cloned()
                    .ok_or_else(|| "item inexistente".to_string())
            })
            .collect()
    }

    fn remove(&self, indices: &[usize]) {
        let mut items = self.lock();
        let mut i = 0;
        items.retain(|_| {
            let keep = !indices.contains(&i);
            i += 1;
            keep
        });
    }
}

fn merge(
    items: &mut Vec<PathBuf>,
    paths: impl IntoIterator<Item = PathBuf>,
    exists: impl Fn(&Path) -> bool,
) -> usize {
    let before = items.len();
    for path in paths {
        if items.len() >= MAX_ITEMS {
            break;
        }
        if !items.contains(&path) && exists(&path) {
            items.push(path);
        }
    }
    items.len() - before
}

fn describe(path: &Path) -> Item {
    let meta = std::fs::metadata(path).ok();
    Item {
        name: path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        ),
        dir: meta.as_ref().is_some_and(|m| m.is_dir()),
        size: meta.filter(|m| m.is_file()).map_or(0, |m| m.len()),
    }
}

fn notify(app: &AppHandle) {
    let _ = app.emit_to(windows::tool_label(TOOL_ID), CHANGED_EVENT, ());
}

/// Drag-drop nativo na janela: os caminhos vêm do SO, nunca do JS.
pub fn on_drop(app: &AppHandle, paths: Vec<PathBuf>) {
    if app.state::<Shelf>().add(paths) > 0 {
        notify(app);
    }
}

fn require(window: &WebviewWindow) -> Result<(), String> {
    if api::require(window, "fs:read")? != TOOL_ID {
        return Err("comando restrito ao drop".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn drop_state(
    window: WebviewWindow,
    shelf: State<'_, Shelf>,
) -> Result<Vec<Item>, String> {
    require(&window)?;
    Ok(shelf.items())
}

#[tauri::command]
pub async fn drop_remove(
    window: WebviewWindow,
    shelf: State<'_, Shelf>,
    indices: Vec<usize>,
) -> Result<(), String> {
    require(&window)?;
    shelf.remove(&indices);
    Ok(())
}

#[tauri::command]
pub async fn drop_clear(window: WebviewWindow, shelf: State<'_, Shelf>) -> Result<(), String> {
    require(&window)?;
    shelf.clear();
    Ok(())
}

/// Começa o arrasto nativo dos itens. O JS chama com o botão ainda pressionado;
/// o loop modal do drag roda na thread principal e a chamada volta na hora.
#[tauri::command]
pub async fn drop_drag_out(
    app: AppHandle,
    window: WebviewWindow,
    shelf: State<'_, Shelf>,
    indices: Vec<usize>,
) -> Result<(), String> {
    require(&window)?;
    let paths = shelf.paths(&indices)?;
    app.run_on_main_thread(move || {
        if let Err(err) = platform::drag_files(&window, &paths) {
            eprintln!("drop: {err}");
        }
    })
    .map_err(|e| e.to_string())
}

/// Só no build de e2e: o drag-drop do SO não é automatizável.
#[tauri::command]
pub async fn drop_add_paths(
    app: AppHandle,
    window: WebviewWindow,
    shelf: State<'_, Shelf>,
    paths: Vec<String>,
) -> Result<(), String> {
    require(&window)?;
    #[cfg(feature = "e2e")]
    {
        shelf.add(paths.into_iter().map(PathBuf::from));
        notify(&app);
        Ok(())
    }
    #[cfg(not(feature = "e2e"))]
    {
        let _ = (app, shelf, paths);
        Err("comando disponível só no build de testes".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn merge_skips_duplicates_and_missing() {
        let mut items = vec![p("a")];
        let added = merge(&mut items, [p("a"), p("b"), p("x"), p("b")], |p| {
            p != Path::new("x")
        });
        assert_eq!(added, 1);
        assert_eq!(items, [p("a"), p("b")]);
    }

    #[test]
    fn merge_stops_at_the_limit() {
        let mut items = Vec::new();
        let added = merge(
            &mut items,
            (0..MAX_ITEMS + 5).map(|i| p(&i.to_string())),
            |_| true,
        );
        assert_eq!(added, MAX_ITEMS);
    }

    #[test]
    fn remove_by_index_and_paths_validates() {
        let shelf = Shelf::default();
        shelf.lock().extend([p("a"), p("b"), p("c")]);
        assert!(shelf.paths(&[3]).is_err());
        assert_eq!(shelf.paths(&[2, 0]).unwrap(), [p("c"), p("a")]);
        shelf.remove(&[0, 2]);
        assert_eq!(*shelf.lock(), [p("b")]);
    }
}
