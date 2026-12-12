//! Código específico de SO. O resto do app chama só estas funções.

use std::{io, path::Path};

#[cfg(windows)]
mod windows;

/// Devolve ao SO as páginas residentes que não estão em uso (ADR 0004).
/// Chamado quando a última janela é destruída. No-op fora do Windows.
pub fn trim_memory() {
    #[cfg(windows)]
    windows::trim_working_set();
}

/// Abre o gerenciador de arquivos com o arquivo selecionado.
pub fn reveal_in_file_manager(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    return windows::reveal_in_explorer(path);

    #[cfg(not(windows))]
    {
        let _ = path;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ainda não suportado neste SO",
        ))
    }
}

/// PID → nome do executável de todos os processos visíveis. Uma chamada,
/// feita só quando a ferramenta de portas pede (nunca em background).
pub fn process_names() -> std::collections::HashMap<u32, String> {
    #[cfg(windows)]
    return windows::process_names();

    #[cfg(not(windows))]
    std::collections::HashMap::new()
}

#[derive(Debug, PartialEq, Eq)]
pub enum KillError {
    /// Processo de outro usuário ou do sistema: exigiria elevação.
    AccessDenied,
    /// Já terminou.
    NotFound,
    Other(String),
}

/// Encerra um processo. Não pede elevação: devolve o erro para a UI explicar.
pub fn kill_process(pid: u32) -> Result<(), KillError> {
    #[cfg(windows)]
    return windows::kill_process(pid);

    #[cfg(not(windows))]
    {
        let _ = pid;
        Err(KillError::Other("ainda não suportado neste SO".into()))
    }
}
