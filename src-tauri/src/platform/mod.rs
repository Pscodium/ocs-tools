//! Código específico de SO. O resto do app chama só estas funções.

#[cfg(windows)]
mod windows;

/// Devolve ao SO as páginas residentes que não estão em uso (ADR 0004).
/// Chamado quando a última janela é destruída. No-op fora do Windows.
pub fn trim_memory() {
    #[cfg(windows)]
    windows::trim_working_set();
}
