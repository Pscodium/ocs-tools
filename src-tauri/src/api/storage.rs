//! Core API: armazenamento chave-valor por ferramenta (`storage`).
//! Um JSON por ferramenta em `<app_data>/storage/<tool-id>.json`, lido e
//! gravado só quando a ferramenta pede.

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde_json::{Map, Value};
use tauri::{Manager, WebviewWindow};

use crate::api;

const MAX_KEY_LEN: usize = 128;

/// Serializa leitura+escrita: duas chamadas seguidas não se atropelam.
static LOCK: Mutex<()> = Mutex::new(());

fn validate_key(key: &str) -> Result<(), String> {
    if key.is_empty() || key.len() > MAX_KEY_LEN {
        Err(format!("chave inválida (1 a {MAX_KEY_LEN} caracteres)"))
    } else {
        Ok(())
    }
}

fn read_all(path: &Path) -> io::Result<Map<String, Value>> {
    match fs::read_to_string(path) {
        Ok(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Map::new()),
        Err(e) => Err(e),
    }
}

pub fn get(path: &Path, key: &str) -> io::Result<Option<Value>> {
    Ok(read_all(path)?.remove(key))
}

/// `null` remove a chave. Escrita atômica (`.tmp` + rename).
pub fn set(path: &Path, key: &str, value: Value) -> io::Result<()> {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = read_all(path)?;
    if value.is_null() {
        all.remove(key);
    } else {
        all.insert(key.to_string(), value);
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec(&all).map_err(io::Error::other)?)?;
    fs::rename(&tmp, path)
}

fn path_for(window: &WebviewWindow, tool_id: &str) -> Result<PathBuf, String> {
    let dir = window
        .app_handle()
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;
    // O id já é validado pelo manifest (`[a-z0-9-.]`): seguro como nome de arquivo.
    Ok(dir.join("storage").join(format!("{tool_id}.json")))
}

#[tauri::command]
pub async fn storage_get(window: WebviewWindow, key: String) -> Result<Option<Value>, String> {
    let tool_id = api::require(&window, "storage")?;
    validate_key(&key)?;
    get(&path_for(&window, &tool_id)?, &key).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn storage_set(window: WebviewWindow, key: String, value: Value) -> Result<(), String> {
    let tool_id = api::require(&window, "storage")?;
    validate_key(&key)?;
    set(&path_for(&window, &tool_id)?, &key, value).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp_file(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ocs-tools-storage-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("dev.ocs.test.json")
    }

    #[test]
    fn missing_file_reads_none_and_set_creates_it() {
        let path = temp_file("create");
        assert_eq!(get(&path, "k").unwrap(), None);
        set(&path, "k", json!(["#FFFFFF"])).unwrap();
        assert_eq!(get(&path, "k").unwrap(), Some(json!(["#FFFFFF"])));
    }

    #[test]
    fn null_removes_and_other_keys_survive() {
        let path = temp_file("remove");
        set(&path, "a", json!(1)).unwrap();
        set(&path, "b", json!("x")).unwrap();
        set(&path, "a", Value::Null).unwrap();
        assert_eq!(get(&path, "a").unwrap(), None);
        assert_eq!(get(&path, "b").unwrap(), Some(json!("x")));
    }

    #[test]
    fn corrupt_file_is_treated_as_empty() {
        let path = temp_file("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ quebrado").unwrap();
        assert_eq!(get(&path, "k").unwrap(), None);
    }

    #[test]
    fn key_limits() {
        assert!(validate_key("").is_err());
        assert!(validate_key(&"k".repeat(129)).is_err());
        assert!(validate_key("history").is_ok());
    }
}
