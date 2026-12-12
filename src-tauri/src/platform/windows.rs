// Declaração direta da kernel32 para não puxar `windows-sys` por duas funções.
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn SetProcessWorkingSetSize(process: isize, min: usize, max: usize) -> i32;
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
