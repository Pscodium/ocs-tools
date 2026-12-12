use std::{
    collections::HashMap, io, os::windows::process::CommandExt, path::Path, process::Command,
};

use super::KillError;

/// `explorer /select,"<caminho>"`. `raw_arg` porque o explorer não entende o
/// quoting padrão do Rust quando o caminho tem espaços.
pub fn reveal_in_explorer(path: &Path) -> io::Result<()> {
    Command::new("explorer")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()
        .map(|_| ())
}

// Declaração direta da kernel32 para não puxar `windows-sys` por poucas funções.
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn SetProcessWorkingSetSize(process: isize, min: usize, max: usize) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Process32FirstW(snapshot: isize, entry: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(snapshot: isize, entry: *mut ProcessEntry32W) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn TerminateProcess(process: isize, exit_code: u32) -> i32;
    fn CloseHandle(handle: isize) -> i32;
    fn WaitForSingleObject(handle: isize, millis: u32) -> u32;
}

const TH32CS_SNAPPROCESS: u32 = 0x2;
const INVALID_HANDLE_VALUE: isize = -1;
const PROCESS_TERMINATE: u32 = 0x0001;
const SYNCHRONIZE: u32 = 0x0010_0000;
/// Depois de encerrar, espera o processo sair para o SO liberar os sockets
/// (senão a lista atualizada ainda mostra a porta).
const EXIT_WAIT_MS: u32 = 2_000;
const ERROR_ACCESS_DENIED: i32 = 5;
const ERROR_INVALID_PARAMETER: i32 = 87;

/// `PROCESSENTRY32W` (tlhelp32.h).
#[repr(C)]
struct ProcessEntry32W {
    size: u32,
    usage: u32,
    process_id: u32,
    default_heap_id: usize,
    module_id: u32,
    threads: u32,
    parent_process_id: u32,
    pri_class_base: i32,
    flags: u32,
    exe_file: [u16; 260],
}

/// Fecha o handle ao sair do escopo.
struct Handle(isize);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: handle válido obtido de CreateToolhelp32Snapshot/OpenProcess.
        unsafe { CloseHandle(self.0) };
    }
}

pub fn process_names() -> HashMap<u32, String> {
    let mut names = HashMap::new();
    // SAFETY: snapshot de processos; o handle é fechado por `Handle`.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return names;
    }
    let snapshot = Handle(snapshot);
    // SAFETY: struct POD; `size` precisa estar preenchido antes da primeira chamada.
    let mut entry: ProcessEntry32W = unsafe { std::mem::zeroed() };
    entry.size = std::mem::size_of::<ProcessEntry32W>() as u32;
    // SAFETY: `entry` vive durante as chamadas e tem o tamanho declarado.
    let mut ok = unsafe { Process32FirstW(snapshot.0, &mut entry) } != 0;
    while ok {
        let len = entry
            .exe_file
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.exe_file.len());
        names.insert(
            entry.process_id,
            String::from_utf16_lossy(&entry.exe_file[..len]),
        );
        // SAFETY: idem.
        ok = unsafe { Process32NextW(snapshot.0, &mut entry) } != 0;
    }
    names
}

pub fn kill_process(pid: u32) -> Result<(), KillError> {
    let classify = |err: io::Error| match err.raw_os_error() {
        Some(ERROR_ACCESS_DENIED) => KillError::AccessDenied,
        Some(ERROR_INVALID_PARAMETER) => KillError::NotFound,
        _ => KillError::Other(err.to_string()),
    };
    // SAFETY: OpenProcess só lê os argumentos; handle fechado por `Handle`.
    let process = unsafe { OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, pid) };
    if process == 0 {
        return Err(classify(io::Error::last_os_error()));
    }
    let process = Handle(process);
    // SAFETY: handle aberto com PROCESS_TERMINATE.
    if unsafe { TerminateProcess(process.0, 1) } == 0 {
        return Err(classify(io::Error::last_os_error()));
    }
    // SAFETY: handle aberto com SYNCHRONIZE. Timeout não é erro: o processo foi encerrado.
    unsafe { WaitForSingleObject(process.0, EXIT_WAIT_MS) };
    Ok(())
}

/// `(usize::MAX, usize::MAX)` = "remova o máximo possível do working set".
/// As páginas voltam sob demanda (soft fault) na próxima abertura.
pub fn trim_working_set() {
    // SAFETY: GetCurrentProcess retorna um pseudo-handle sempre válido;
    // SetProcessWorkingSetSize não toca em memória do chamador.
    unsafe {
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_names_include_current_process() {
        let names = process_names();
        let me = names
            .get(&std::process::id())
            .expect("processo atual na lista");
        assert!(me.to_lowercase().ends_with(".exe"), "{me}");
    }

    #[test]
    fn kill_nonexistent_pid_is_not_found() {
        // PIDs no Windows são múltiplos de 4; um ímpar nunca existe.
        assert_eq!(kill_process(4_000_001), Err(KillError::NotFound));
    }

    #[test]
    fn kill_and_reap_child_process() {
        let mut child = Command::new("cmd")
            .args(["/c", "ping -n 30 127.0.0.1 >nul"])
            .spawn()
            .unwrap();
        kill_process(child.id()).unwrap();
        let status = child.wait().unwrap();
        assert_eq!(status.code(), Some(1));
    }
}
