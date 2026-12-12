//! Medição opt-in de tempos de abertura. Só grava com `OCS_PERF=1` no ambiente;
//! fora disso é uma checagem de `OnceLock` por abertura de janela.

use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Mutex, OnceLock},
    time::Instant,
};

use tauri::{AppHandle, Manager};

fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("OCS_PERF").is_ok_and(|v| v == "1"))
}

static PENDING: Mutex<Option<(&'static str, Instant)>> = Mutex::new(None);

/// Marca o início de uma abertura (ex.: atalho pressionado).
pub fn start(label: &'static str) {
    if enabled() {
        *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some((label, Instant::now()));
    }
}

/// Etapa intermediária (não encerra a medição): grava `<label>:<step>`.
pub fn mark(app: &AppHandle, label: &'static str, step: &str) {
    if !enabled() {
        return;
    }
    let pending = *PENDING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((started_label, at)) = pending {
        if started_label == label {
            write(app, &format!("{label}:{step}"), at);
        }
    }
}

/// Fecha a medição aberta por `start` e grava em `<app_log_dir>/perf.log`.
pub fn finish(app: &AppHandle, label: &'static str) {
    if !enabled() {
        return;
    }
    let Some((started_label, at)) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take() else {
        return;
    };
    if started_label == label {
        write(app, label, at);
    }
}

fn write(app: &AppHandle, name: &str, at: Instant) {
    let ms = at.elapsed().as_secs_f64() * 1000.0;
    let Ok(dir) = app.path().app_log_dir() else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("perf.log"))
    {
        let _ = writeln!(file, "{name}	{ms:.1}");
    }
}
