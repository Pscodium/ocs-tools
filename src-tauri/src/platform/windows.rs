use std::{
    collections::HashMap, io, os::windows::process::CommandExt, path::Path, process::Command,
};

use super::{Frame, KillError};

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
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(mem: isize) -> *mut u16;
    fn GlobalUnlock(mem: isize) -> i32;
    fn GlobalFree(mem: isize) -> isize;
    fn GlobalSize(mem: isize) -> usize;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        op: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}

#[link(name = "user32")]
extern "system" {
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn OpenClipboard(hwnd: isize) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, mem: isize) -> isize;
    fn GetClipboardData(format: u32) -> isize;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn CreateCompatibleBitmap(hdc: isize, width: i32, height: i32) -> isize;
    fn SelectObject(hdc: isize, object: isize) -> isize;
    #[allow(clippy::too_many_arguments)]
    fn BitBlt(
        dst: isize,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        src: isize,
        src_x: i32,
        src_y: i32,
        rop: u32,
    ) -> i32;
    fn GetDIBits(
        hdc: isize,
        bitmap: isize,
        start: u32,
        lines: u32,
        bits: *mut u8,
        info: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    fn DeleteObject(object: isize) -> i32;
    fn DeleteDC(hdc: isize) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: isize, attribute: u32, value: *const i32, size: u32) -> i32;
}

const DWMWA_TRANSITIONS_FORCEDISABLED: u32 = 3;

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(alg: isize, buf: *mut u8, len: u32, flags: u32) -> i32;
}

const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x2;

pub fn random_bytes<const N: usize>() -> io::Result<[u8; N]> {
    let mut buf = [0u8; N];
    // SAFETY: `buf` tem N bytes; sem handle de algoritmo com a flag do RNG do sistema.
    let status = unsafe {
        BCryptGenRandom(
            0,
            buf.as_mut_ptr(),
            N as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status == 0 {
        Ok(buf)
    } else {
        Err(io::Error::other(format!("BCryptGenRandom: 0x{status:08x}")))
    }
}

pub fn disable_transitions(hwnd: isize) {
    let on: i32 = 1;
    // SAFETY: `on` vive durante a chamada; hwnd vem de uma janela viva.
    unsafe { DwmSetWindowAttribute(hwnd, DWMWA_TRANSITIONS_FORCEDISABLED, &on, 4) };
}

const SRCCOPY: u32 = 0x00CC_0020;
/// Inclui janelas em camadas (transparentes) na captura.
const CAPTUREBLT: u32 = 0x4000_0000;
const DIB_RGB_COLORS: u32 = 0;
const BI_RGB: u32 = 0;
const CF_UNICODETEXT: u32 = 13;
const GMEM_MOVEABLE: u32 = 0x0002;

/// `BITMAPINFO` com `BITMAPINFOHEADER` (wingdi.h).
#[repr(C)]
struct BitmapInfo {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bit_count: u16,
    compression: u32,
    size_image: u32,
    x_pels_per_meter: i32,
    y_pels_per_meter: i32,
    clr_used: u32,
    clr_important: u32,
    colors: [u32; 1],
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

/// BitBlt da tela para um bitmap em memória e leitura dos pixels. O app é
/// per-monitor DPI aware (tao), então as coordenadas são pixels físicos.
pub fn capture_screen(x: i32, y: i32, width: u32, height: u32) -> io::Result<Frame> {
    let (w, h) = (width as i32, height as i32);
    if w <= 0 || h <= 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "área vazia"));
    }
    let gdi_err = |what: &str| io::Error::other(format!("{what} falhou"));

    // SAFETY: handles GDI criados aqui e liberados no fim, em qualquer caminho.
    // `buf` tem exatamente w*h*4 bytes, o que GetDIBits escreve para 32 bpp.
    unsafe {
        let screen = GetDC(0);
        if screen == 0 {
            return Err(gdi_err("GetDC"));
        }
        let mem = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, h);
        let result = if mem == 0 || bitmap == 0 {
            Err(gdi_err("CreateCompatibleBitmap"))
        } else {
            let old = SelectObject(mem, bitmap);
            let copied = BitBlt(mem, 0, 0, w, h, screen, x, y, SRCCOPY | CAPTUREBLT) != 0;
            // GetDIBits exige o bitmap fora de qualquer DC.
            SelectObject(mem, old);
            if copied {
                let mut info: BitmapInfo = std::mem::zeroed();
                info.size = (std::mem::size_of::<BitmapInfo>() - 4) as u32;
                info.width = w;
                info.height = -h; // negativo = linhas de cima para baixo
                info.planes = 1;
                info.bit_count = 32;
                info.compression = BI_RGB;
                let mut buf = vec![0u8; width as usize * height as usize * 4];
                let lines = GetDIBits(
                    mem,
                    bitmap,
                    0,
                    height,
                    buf.as_mut_ptr(),
                    &mut info,
                    DIB_RGB_COLORS,
                );
                if lines == h {
                    for px in buf.as_chunks_mut::<4>().0 {
                        px.swap(0, 2); // BGRA → RGBA
                        px[3] = 255;
                    }
                    Ok(Frame {
                        width,
                        height,
                        rgba: buf,
                    })
                } else {
                    Err(gdi_err("GetDIBits"))
                }
            } else {
                Err(gdi_err("BitBlt"))
            }
        };
        if bitmap != 0 {
            DeleteObject(bitmap);
        }
        if mem != 0 {
            DeleteDC(mem);
        }
        ReleaseDC(0, screen);
        result
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// `ShellExecuteW("open", url)`. A URL já foi validada (http/https/mailto).
pub fn open_url(url: &str) -> io::Result<()> {
    let (op, file) = (wide("open"), wide(url));
    // SAFETY: strings terminadas em nul vivas durante a chamada.
    let code = unsafe {
        ShellExecuteW(
            0,
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if code > 32 {
        Ok(())
    } else {
        Err(io::Error::other(format!("ShellExecute: {code}")))
    }
}

fn open_clipboard() -> io::Result<()> {
    for _ in 0..10 {
        // SAFETY: sem janela dona (0); quem chama fecha.
        if unsafe { OpenClipboard(0) } != 0 {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    Err(io::Error::last_os_error())
}

pub fn get_clipboard_text() -> io::Result<Option<String>> {
    open_clipboard()?;
    // SAFETY: handle do clipboard só é lido entre Lock/Unlock e com o
    // tamanho de GlobalSize; o clipboard é fechado em todos os caminhos.
    let result = unsafe {
        let mem = GetClipboardData(CF_UNICODETEXT);
        if mem == 0 {
            Ok(None)
        } else {
            let ptr = GlobalLock(mem);
            if ptr.is_null() {
                Err(io::Error::last_os_error())
            } else {
                let max = GlobalSize(mem) / 2;
                let slice = std::slice::from_raw_parts(ptr, max);
                let len = slice.iter().position(|&c| c == 0).unwrap_or(max);
                let text = String::from_utf16_lossy(&slice[..len]);
                GlobalUnlock(mem);
                Ok(Some(text))
            }
        }
    };
    // SAFETY: aberto acima.
    unsafe { CloseClipboard() };
    result
}

/// `CF_UNICODETEXT`. Outro app pode estar com o clipboard aberto: tenta por ~100 ms.
pub fn set_clipboard_text(text: &str) -> io::Result<()> {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let mut opened = false;
    for _ in 0..10 {
        // SAFETY: sem janela dona (0); fechado no fim.
        if unsafe { OpenClipboard(0) } != 0 {
            opened = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    if !opened {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: memória global alocada com o tamanho de `wide`; depois do
    // SetClipboardData bem-sucedido ela passa a ser do sistema.
    let result = unsafe {
        if EmptyClipboard() == 0 {
            Err(io::Error::last_os_error())
        } else {
            let mem = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
            if mem == 0 {
                Err(io::Error::last_os_error())
            } else {
                let ptr = GlobalLock(mem);
                if ptr.is_null() {
                    let err = io::Error::last_os_error();
                    GlobalFree(mem);
                    Err(err)
                } else {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                    GlobalUnlock(mem);
                    if SetClipboardData(CF_UNICODETEXT, mem) == 0 {
                        let err = io::Error::last_os_error();
                        GlobalFree(mem);
                        Err(err)
                    } else {
                        Ok(())
                    }
                }
            }
        }
    };
    // SAFETY: aberto acima.
    unsafe { CloseClipboard() };
    result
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
    fn captures_screen_area_as_opaque_rgba() {
        let frame = capture_screen(0, 0, 16, 8).unwrap();
        assert_eq!((frame.width, frame.height), (16, 8));
        assert_eq!(frame.rgba.len(), 16 * 8 * 4);
        assert!(frame.rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
    }

    #[test]
    fn random_bytes_differ() {
        let a = random_bytes::<16>().unwrap();
        let b = random_bytes::<16>().unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn capture_rejects_empty_area() {
        assert!(capture_screen(0, 0, 0, 10).is_err());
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
