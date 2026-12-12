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
