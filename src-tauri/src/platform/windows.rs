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

/// `CF_UNICODETEXT`.
pub fn set_clipboard_text(text: &str) -> io::Result<()> {
    let bytes: Vec<u8> = text
        .encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect();
    set_clipboard(CF_UNICODETEXT, &bytes)
}

const CF_DIB: u32 = 8;

/// `CF_DIB` 32 bpp (BGRA, de baixo para cima), o formato que Paint, Office,
/// Teams e navegadores aceitam colar.
pub fn set_clipboard_image(width: u32, height: u32, rgba: &[u8]) -> io::Result<()> {
    set_clipboard(CF_DIB, &dib(width, height, rgba))
}

pub(super) fn dib(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row = width as usize * 4;
    let mut out = Vec::with_capacity(40 + rgba.len());
    out.extend_from_slice(&40u32.to_le_bytes()); // biSize
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes()); // > 0: de baixo para cima
    out.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    out.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&(rgba.len() as u32).to_le_bytes());
    out.extend_from_slice(&[0; 16]); // resolução e paleta
    for y in (0..height as usize).rev() {
        for px in rgba[y * row..(y + 1) * row].as_chunks::<4>().0 {
            out.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
    }
    out
}

/// Substitui o conteúdo do clipboard por um único formato. Outro app pode
/// estar com o clipboard aberto: tenta por ~100 ms.
fn set_clipboard(format: u32, bytes: &[u8]) -> io::Result<()> {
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
    // SAFETY: memória global alocada com o tamanho de `bytes`; depois do
    // SetClipboardData bem-sucedido ela passa a ser do sistema.
    let result = unsafe {
        if EmptyClipboard() == 0 {
            Err(io::Error::last_os_error())
        } else {
            let mem = GlobalAlloc(GMEM_MOVEABLE, bytes.len());
            if mem == 0 {
                Err(io::Error::last_os_error())
            } else {
                let ptr = GlobalLock(mem);
                if ptr.is_null() {
                    let err = io::Error::last_os_error();
                    GlobalFree(mem);
                    Err(err)
                } else {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.cast::<u8>(), bytes.len());
                    GlobalUnlock(mem);
                    if SetClipboardData(format, mem) == 0 {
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

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(
        key: isize,
        subkey: *const u16,
        value: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut std::ffi::c_void,
        len: *mut u32,
    ) -> i32;
}

/// `AppsUseLightTheme` do usuário. Sem o valor (Windows antigo), escuro.
pub fn system_prefers_dark() -> bool {
    const HKEY_CURRENT_USER: isize = 0x8000_0001_u32 as i32 as isize;
    const RRF_RT_REG_DWORD: u32 = 0x10;
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value = wide("AppsUseLightTheme");
    let mut data = 0u32;
    let mut len = 4u32;
    // SAFETY: strings terminadas em nul; `data` tem os 4 bytes de um DWORD.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut len,
        )
    };
    status != 0 || data == 0
}

// --- Drag-out (ocs-drop) -----------------------------------------------------
// O shell monta o IDataObject (CF_HDROP, shell IDList, etc.) e o drop source
// padrão (`SHDoDragDrop` com `pdsrc` nulo): nada de implementar COM à mão.

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

const IID_IDATAOBJECT: Guid = Guid(0x0000_010e, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const DROPEFFECT_COPY: u32 = 1;
const DROPEFFECT_LINK: u32 = 4;

#[link(name = "shell32")]
extern "system" {
    fn SHParseDisplayName(
        name: *const u16,
        bind_ctx: *mut std::ffi::c_void,
        pidl: *mut *mut std::ffi::c_void,
        sfgao_in: u32,
        sfgao_out: *mut u32,
    ) -> i32;
    fn SHCreateDataObject(
        folder: *const std::ffi::c_void,
        cidl: u32,
        apidl: *const *const std::ffi::c_void,
        inner: *mut std::ffi::c_void,
        riid: *const Guid,
        out: *mut *mut std::ffi::c_void,
    ) -> i32;
    fn SHDoDragDrop(
        hwnd: isize,
        data: *mut std::ffi::c_void,
        source: *mut std::ffi::c_void,
        effects: u32,
        effect: *mut u32,
    ) -> i32;
    fn ILFindLastID(pidl: *const std::ffi::c_void) -> *mut std::ffi::c_void;
    fn ILFree(pidl: *mut std::ffi::c_void);
}

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(key: i32) -> i16;
    fn GetSystemMetrics(index: i32) -> i32;
}

/// Botão primário do mouse pressionado agora (respeita botões trocados).
fn primary_button_down() -> bool {
    const SM_SWAPBUTTON: i32 = 23;
    // SAFETY: funções sem ponteiros.
    unsafe {
        let key = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            2
        } else {
            1
        };
        GetAsyncKeyState(key) as u16 & 0x8000 != 0
    }
}

/// PIDL absoluto, liberado no drop.
struct Pidl(*mut std::ffi::c_void);

impl Pidl {
    fn parse(path: &Path) -> io::Result<Self> {
        let name = wide(&path.to_string_lossy());
        let mut pidl = std::ptr::null_mut();
        // SAFETY: string terminada em nul; `pidl` recebe memória do shell.
        let hr = unsafe {
            SHParseDisplayName(
                name.as_ptr(),
                std::ptr::null_mut(),
                &mut pidl,
                0,
                std::ptr::null_mut(),
            )
        };
        if hr < 0 || pidl.is_null() {
            return Err(io::Error::other(format!(
                "'{}' não encontrado (0x{hr:08X})",
                path.display()
            )));
        }
        Ok(Self(pidl))
    }
}

impl Drop for Pidl {
    fn drop(&mut self) {
        // SAFETY: alocado por SHParseDisplayName, liberado uma vez.
        unsafe { ILFree(self.0) };
    }
}

/// Arrasto nativo de arquivos para fora (Explorer, Teams, navegador...).
/// Bloqueia até soltar: chamar na thread principal (STA, OLE já iniciado pelo
/// tao) com o botão do mouse ainda pressionado. Devolve o efeito (0 = cancelado).
pub fn drag_files(hwnd: isize, paths: &[std::path::PathBuf]) -> io::Result<u32> {
    // Botão já solto (clique rápido): o loop modal do DoDragDrop ficaria
    // esperando a próxima mensagem de mouse e travaria a thread principal.
    if paths.is_empty() || !primary_button_down() {
        return Ok(0);
    }
    let items = paths
        .iter()
        .map(|p| Pidl::parse(p))
        .collect::<io::Result<Vec<_>>>()?;
    // Mesma pasta (caso comum): pasta pai + filhos. Senão, desktop + absolutos.
    let parent = paths[0].parent();
    let same_parent = parent.is_some() && paths.iter().all(|p| p.parent() == parent);
    let folder = match parent {
        Some(dir) if same_parent => Some(Pidl::parse(dir)?),
        _ => None,
    };
    let children: Vec<*const std::ffi::c_void> = items
        .iter()
        .map(|p| match folder {
            // SAFETY: PIDL válido; o ponteiro aponta para dentro dele.
            Some(_) => (unsafe { ILFindLastID(p.0) }) as *const _,
            None => p.0 as *const _,
        })
        .collect();

    let mut data = std::ptr::null_mut();
    // SAFETY: PIDLs vivos durante a chamada (o shell copia); `data` recebe um
    // IDataObject com uma referência, solta no fim via vtable[2] (Release).
    unsafe {
        let hr = SHCreateDataObject(
            folder
                .as_ref()
                .map_or(std::ptr::null(), |f| f.0 as *const _),
            children.len() as u32,
            children.as_ptr(),
            std::ptr::null_mut(),
            &IID_IDATAOBJECT,
            &mut data,
        );
        if hr < 0 || data.is_null() {
            return Err(io::Error::other(format!("SHCreateDataObject: 0x{hr:08X}")));
        }
        let mut effect = 0u32;
        let hr = SHDoDragDrop(
            hwnd,
            data,
            std::ptr::null_mut(),
            DROPEFFECT_COPY | DROPEFFECT_LINK,
            &mut effect,
        );
        let vtable =
            *(data as *const *const unsafe extern "system" fn(*mut std::ffi::c_void) -> u32);
        (*vtable.add(2))(data);
        // DRAGDROP_S_DROP (0x40100) e DRAGDROP_S_CANCEL (0x40101) são sucesso.
        if hr < 0 {
            return Err(io::Error::other(format!("SHDoDragDrop: 0x{hr:08X}")));
        }
        Ok(if hr == 0x0004_0101 { 0 } else { effect })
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
