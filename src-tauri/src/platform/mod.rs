//! Código específico de SO. O resto do app chama só estas funções.

use std::{io, path::Path};

#[cfg(windows)]
mod env;
#[cfg(windows)]
mod ocr;
#[cfg(windows)]
mod windows;

/// Devolve ao SO as páginas residentes que não estão em uso (ADR 0004).
/// Chamado quando a última janela é destruída. No-op fora do Windows.
pub fn trim_memory() {
    #[cfg(windows)]
    windows::trim_working_set();
}

/// Bytes aleatórios do gerador criptográfico do SO (tokens do share).
pub fn random_bytes<const N: usize>() -> io::Result<[u8; N]> {
    #[cfg(windows)]
    return windows::random_bytes();

    #[cfg(not(windows))]
    {
        use std::io::Read;
        let mut buf = [0u8; N];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut buf)?;
        Ok(buf)
    }
}

/// Texto da área de transferência (`None` se não houver texto).
pub fn get_clipboard_text() -> io::Result<Option<String>> {
    #[cfg(windows)]
    return windows::get_clipboard_text();

    #[cfg(not(windows))]
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "ainda não suportado neste SO",
    ))
}

/// Variável de ambiente persistida (ocs-env). `expanded` = `value` com `%VAR%` resolvido.
#[derive(Debug, Clone, serde::Serialize)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
    pub expanded: String,
}

/// Variáveis do usuário (`system = false`) ou do sistema, como estão gravadas no SO.
pub fn env_vars(system: bool) -> io::Result<Vec<EnvVar>> {
    #[cfg(windows)]
    return env::env_vars(system);

    #[cfg(not(windows))]
    {
        // Fora do Windows não há separação usuário/sistema: devolve o ambiente do processo.
        if system {
            return Ok(Vec::new());
        }
        let mut vars: Vec<EnvVar> = std::env::vars()
            .map(|(name, value)| EnvVar {
                expanded: value.clone(),
                name,
                value,
            })
            .collect();
        vars.sort_by_key(|v| v.name.to_lowercase());
        Ok(vars)
    }
}

/// Abre uma URL (já validada) no app padrão.
pub fn open_url(url: &str) -> io::Result<()> {
    #[cfg(windows)]
    return windows::open_url(url);

    #[cfg(not(windows))]
    {
        let _ = url;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ainda não suportado neste SO",
        ))
    }
}

/// Desliga as animações do DWM (fade ao abrir/esconder) da janela. A paleta
/// precisa sumir na hora antes de uma captura de tela. No-op fora do Windows.
pub fn disable_transitions(window: &tauri::WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        windows::disable_transitions(hwnd.0 as isize);
    }
    #[cfg(not(windows))]
    let _ = window;
}

/// O Windows está no tema escuro para apps (decide a cor da moldura antes do
/// WebView2 subir). Fora do Windows, escuro.
pub fn system_prefers_dark() -> bool {
    #[cfg(windows)]
    return windows::system_prefers_dark();

    #[cfg(not(windows))]
    true
}

/// Arrasta arquivos da janela para outro app (drag nativo do SO). Bloqueia até
/// soltar; chamar na thread principal com o botão do mouse pressionado.
/// Devolve o efeito (0 = cancelado).
pub fn drag_files(window: &tauri::WebviewWindow, paths: &[std::path::PathBuf]) -> io::Result<u32> {
    #[cfg(windows)]
    {
        let hwnd = window.hwnd().map_err(io::Error::other)?;
        windows::drag_files(hwnd.0 as isize, paths)
    }

    #[cfg(not(windows))]
    {
        let _ = (window, paths);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ainda não suportado neste SO",
        ))
    }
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

/// Pixels RGBA (alpha sempre 255) de uma área da tela, em pixels físicos.
#[derive(Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Captura uma área da tela uma única vez (coordenadas físicas da área de
/// trabalho virtual). Chamado só quando um overlay abre.
pub fn capture_screen(x: i32, y: i32, width: u32, height: u32) -> io::Result<Frame> {
    #[cfg(windows)]
    return windows::capture_screen(x, y, width, height);

    #[cfg(not(windows))]
    {
        let _ = (x, y, width, height);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ainda não suportado neste SO",
        ))
    }
}

/// Coloca uma imagem RGBA na área de transferência.
pub fn set_clipboard_image(width: u32, height: u32, rgba: &[u8]) -> io::Result<()> {
    #[cfg(windows)]
    return windows::set_clipboard_image(width, height, rgba);

    #[cfg(not(windows))]
    {
        let _ = (width, height, rgba);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ainda não suportado neste SO",
        ))
    }
}

/// Coloca texto na área de transferência.
pub fn set_clipboard_text(text: &str) -> io::Result<()> {
    #[cfg(windows)]
    return windows::set_clipboard_text(text);

    #[cfg(not(windows))]
    {
        let _ = text;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ainda não suportado neste SO",
        ))
    }
}

/// Reconhece o texto de uma imagem com o OCR do SO. Bloqueante.
pub fn recognize_text(frame: &Frame) -> io::Result<String> {
    #[cfg(windows)]
    return ocr::recognize(frame);

    #[cfg(not(windows))]
    {
        let _ = frame;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ainda não suportado neste SO",
        ))
    }
}
