//! ocs-share: arquivos escolhidos pelo usuário servidos por HTTP na LAN, com
//! token aleatório na URL e QR code. O servidor (std::net, uma thread de
//! accept + uma por conexão) só existe enquanto há arquivo compartilhado e cai
//! ao fechar a janela, ao remover o último arquivo ou no timeout (ADR 0010).

use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        Arc, Mutex, MutexGuard, RwLock,
    },
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{
    api,
    core::{settings::SettingsState, windows},
    platform,
};

pub const TOOL_ID: &str = "dev.ocs.share";
/// Avisa a janela que o estado mudou (arquivo solto, download, timeout).
pub const CHANGED_EVENT: &str = "share-changed";

pub(crate) const READ_TIMEOUT: Duration = Duration::from_secs(10);
pub(crate) const WRITE_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const MAX_LINE: u64 = 8 * 1024;
pub(crate) const MAX_HEADERS: usize = 100;

#[derive(Debug, Clone)]
pub struct SharedFile {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
}

/// Servidor vivo. Derrubado no `Drop`.
struct Server {
    port: u16,
    token: String,
    stop: Arc<AtomicBool>,
    deadline: Arc<Mutex<Instant>>,
    timer: thread::Thread,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Acorda o `accept` bloqueado para a thread ver o `stop` e sair.
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let _ = TcpStream::connect_timeout(&addr, Duration::from_millis(500));
        self.timer.unpark();
    }
}

#[derive(Default)]
struct Inner {
    files: Arc<RwLock<Vec<SharedFile>>>,
    server: Option<Server>,
    selected_ip: Option<String>,
    downloads: Arc<AtomicU32>,
    expired: bool,
}

/// Estado do share. Em idle: lista vazia e nenhum servidor/thread.
#[derive(Default)]
pub struct Share(Mutex<Inner>);

impl Share {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Adiciona arquivos (ignora pastas e repetidos) e sobe o servidor se preciso.
    pub fn add(&self, app: &AppHandle, paths: Vec<PathBuf>) -> Result<(), String> {
        let mut inner = self.lock();
        {
            let mut files = inner.files.write().unwrap_or_else(|e| e.into_inner());
            for path in paths {
                let Ok(meta) = path.metadata() else { continue };
                if !meta.is_file() || files.iter().any(|f| f.path == path) {
                    continue;
                }
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "arquivo".into());
                files.push(SharedFile {
                    path,
                    name,
                    size: meta.len(),
                });
            }
            if files.is_empty() {
                return Ok(());
            }
        }
        inner.expired = false;
        if inner.server.is_none() {
            let server = start(app, inner.files.clone(), inner.downloads.clone())
                .map_err(|e| format!("não foi possível iniciar o servidor: {e}"))?;
            inner.server = Some(server);
        }
        Ok(())
    }

    pub fn remove(&self, index: usize) {
        let mut inner = self.lock();
        let empty = {
            let mut files = inner.files.write().unwrap_or_else(|e| e.into_inner());
            if index < files.len() {
                files.remove(index);
            }
            files.is_empty()
        };
        if empty {
            inner.server = None;
        }
    }

    /// Para tudo: servidor, lista e contador. Chamado ao fechar a janela.
    pub fn stop(&self) {
        let mut inner = self.lock();
        inner.server = None;
        inner
            .files
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        inner.downloads.store(0, Ordering::Relaxed);
        inner.expired = false;
    }

    fn expire(&self) {
        let mut inner = self.lock();
        inner.server = None;
        inner
            .files
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        inner.expired = true;
    }

    fn extend(&self, app: &AppHandle) {
        let inner = self.lock();
        if let Some(server) = &inner.server {
            *server.deadline.lock().unwrap_or_else(|e| e.into_inner()) =
                Instant::now() + timeout(app);
            server.timer.unpark();
        }
    }

    fn state(&self) -> ShareState {
        let inner = self.lock();
        let files: Vec<FileInfo> = inner
            .files
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .map(|f| FileInfo {
                name: f.name.clone(),
                size: f.size,
            })
            .collect();
        let interfaces =
            rank_interfaces(local_ip_address::list_afinet_netifas().unwrap_or_default());
        let selected = inner
            .selected_ip
            .clone()
            .filter(|ip| interfaces.iter().any(|i| &i.ip == ip))
            .or_else(|| interfaces.first().map(|i| i.ip.clone()));

        let (url, expires_in_secs) = match (&inner.server, &selected) {
            (Some(server), Some(ip)) => {
                let deadline = *server.deadline.lock().unwrap_or_else(|e| e.into_inner());
                (
                    Some(format!("http://{ip}:{}/{}/", server.port, server.token)),
                    Some(deadline.saturating_duration_since(Instant::now()).as_secs()),
                )
            }
            _ => (None, None),
        };
        let qr_svg = url.as_deref().and_then(qr_svg);
        ShareState {
            files,
            interfaces,
            selected_ip: selected,
            url,
            qr_svg,
            expires_in_secs,
            downloads: inner.downloads.load(Ordering::Relaxed),
            expired: inner.expired,
        }
    }
}

pub(crate) fn timeout(app: &AppHandle) -> Duration {
    let minutes = app
        .state::<SettingsState>()
        .get()
        .share_timeout_minutes
        .max(1);
    Duration::from_secs(u64::from(minutes) * 60)
}

fn notify(app: &AppHandle) {
    let _ = app.emit_to(windows::tool_label(TOOL_ID), CHANGED_EVENT, ());
}

fn start(
    app: &AppHandle,
    files: Arc<RwLock<Vec<SharedFile>>>,
    downloads: Arc<AtomicU32>,
) -> io::Result<Server> {
    // 0.0.0.0: precisa ser alcançável pelo celular. O firewall do Windows pede
    // permissão na primeira vez (docs/testing.md).
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    let port = listener.local_addr()?.port();
    let token: String = platform::random_bytes::<16>()?
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let stop = Arc::new(AtomicBool::new(false));
    let deadline = Arc::new(Mutex::new(Instant::now() + timeout(app)));

    {
        let (stop, token, app) = (stop.clone(), token.clone(), app.clone());
        thread::Builder::new()
            .name("share-accept".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let (token, files, downloads, app) =
                        (token.clone(), files.clone(), downloads.clone(), app.clone());
                    thread::spawn(move || {
                        if let Ok(true) = serve(stream, &token, &files) {
                            downloads.fetch_add(1, Ordering::Relaxed);
                            notify(&app);
                        }
                    });
                }
            })?;
    }

    let timer = {
        let (stop, deadline, app) = (stop.clone(), deadline.clone(), app.clone());
        thread::Builder::new()
            .name("share-timer".into())
            .spawn(move || loop {
                // Dorme até o prazo (sem polling); `extend` e o `Drop` acordam antes.
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let due = *deadline.lock().unwrap_or_else(|e| e.into_inner());
                let now = Instant::now();
                if now >= due {
                    app.state::<Share>().expire();
                    notify(&app);
                    break;
                }
                thread::park_timeout(due - now);
            })?
            .thread()
            .clone()
    };

    Ok(Server {
        port,
        token,
        stop,
        deadline,
        timer,
    })
}

#[derive(Debug, PartialEq)]
enum Route {
    Index,
    File(usize),
    NotFound,
    BadMethod,
}

/// `/<token>/` lista; `/<token>/<i>/<nome>` baixa. Sem o token certo, sempre 404.
fn route(method: &str, target: &str, token: &str, count: usize) -> Route {
    let path = target.split(['?', '#']).next().unwrap_or_default();
    let Some(rest) = path.strip_prefix('/').and_then(|p| p.strip_prefix(token)) else {
        return Route::NotFound;
    };
    if !(rest.is_empty() || rest.starts_with('/')) {
        return Route::NotFound;
    }
    if method != "GET" {
        return Route::BadMethod;
    }
    let segment = rest
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default();
    if segment.is_empty() {
        return Route::Index;
    }
    match segment.parse::<usize>() {
        Ok(i) if i < count => Route::File(i),
        _ => Route::NotFound,
    }
}

/// Atende uma conexão. `Ok(true)` = um arquivo foi enviado por inteiro.
fn serve(mut stream: TcpStream, token: &str, files: &RwLock<Vec<SharedFile>>) -> io::Result<bool> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    (&mut reader).take(MAX_LINE).read_line(&mut request)?;
    for _ in 0..MAX_HEADERS {
        let mut header = String::new();
        let n = (&mut reader).take(MAX_LINE).read_line(&mut header)?;
        if n == 0 || header == "\r\n" || header == "\n" {
            break;
        }
    }
    let mut parts = request.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let snapshot = files.read().unwrap_or_else(|e| e.into_inner()).clone();

    match route(method, target, token, snapshot.len()) {
        Route::Index => {
            respond(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                index_html(token, &snapshot).as_bytes(),
            )?;
            Ok(false)
        }
        Route::File(i) => send_file(&mut stream, &snapshot[i]),
        Route::NotFound => {
            respond(
                &mut stream,
                "404 Not Found",
                "text/plain; charset=utf-8",
                "Link inválido ou expirado.".as_bytes(),
            )?;
            Ok(false)
        }
        Route::BadMethod => {
            respond(
                &mut stream,
                "405 Method Not Allowed",
                "text/plain; charset=utf-8",
                b"",
            )?;
            Ok(false)
        }
    }
}

pub(crate) fn respond(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

fn send_file(stream: &mut TcpStream, file: &SharedFile) -> io::Result<bool> {
    let mut f = match File::open(&file.path) {
        Ok(f) => f,
        Err(_) => {
            respond(
                stream,
                "410 Gone",
                "text/plain; charset=utf-8",
                "Arquivo não está mais disponível.".as_bytes(),
            )?;
            return Ok(false);
        }
    };
    let len = f.metadata()?.len();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {len}\r\nContent-Disposition: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        content_disposition(&file.name)
    )?;
    let sent = io::copy(&mut f, stream)?;
    Ok(sent == len)
}

/// RFC 5987 (`filename*`) + fallback ASCII para navegadores antigos.
fn content_disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!(
        "attachment; filename=\"{ascii}\"; filename*=UTF-8''{}",
        pct_encode(name)
    )
}

pub(crate) fn pct_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

pub(crate) fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit]).replace('.', ",")
    }
}

fn index_html(token: &str, files: &[SharedFile]) -> String {
    let items: String = files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            format!(
                "<li><a href=\"/{token}/{i}/{}\">{}</a><span>{}</span></li>",
                pct_encode(&f.name),
                html_escape(&f.name),
                human_size(f.size)
            )
        })
        .collect();
    format!(
        "<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>OCS Share</title>\
<style>body{{font:16px system-ui,sans-serif;margin:0;padding:24px;background:#1b1c1f;color:#e8e8ea}}\
h1{{font-size:18px}}ul{{list-style:none;padding:0}}li{{display:flex;justify-content:space-between;gap:12px;\
padding:14px;margin:8px 0;border:1px solid #2e3035;border-radius:8px}}a{{color:#5b8cff;word-break:break-all}}\
span{{color:#8b8d93;white-space:nowrap}}</style></head><body><h1>Arquivos compartilhados</h1><ul>{items}</ul></body></html>"
    )
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetInterface {
    pub name: String,
    pub ip: String,
    /// Rede privada comum (Wi-Fi/Ethernet). VPN e adaptadores virtuais vêm depois.
    pub recommended: bool,
}

const VIRTUAL_HINTS: &[&str] = &[
    "vpn",
    "virtual",
    "vethernet",
    "wsl",
    "hyper-v",
    "tailscale",
    "zerotier",
    "vmware",
    "virtualbox",
    "docker",
    "tap",
    "tun",
    "wireguard",
    "fortinet",
    "cisco",
    "anyconnect",
    "globalprotect",
    "loopback",
    "bluetooth",
];

pub(crate) fn rank_interfaces(list: Vec<(String, IpAddr)>) -> Vec<NetInterface> {
    let mut out: Vec<NetInterface> = Vec::new();
    for (name, ip) in list {
        let IpAddr::V4(v4) = ip else { continue };
        if v4.is_loopback() || v4.is_link_local() || v4.is_unspecified() {
            continue;
        }
        let ip = v4.to_string();
        if out.iter().any(|i| i.ip == ip) {
            continue;
        }
        let lower = name.to_lowercase();
        let recommended = v4.is_private() && !VIRTUAL_HINTS.iter().any(|h| lower.contains(h));
        out.push(NetInterface {
            name,
            ip,
            recommended,
        });
    }
    out.sort_by_key(|i| !i.recommended);
    out
}

pub(crate) fn qr_svg(url: &str) -> Option<String> {
    let code = qrcode::QrCode::new(url.as_bytes()).ok()?;
    Some(
        code.render::<qrcode::render::svg::Color>()
            .min_dimensions(220, 220)
            .dark_color(qrcode::render::svg::Color("#000000"))
            .light_color(qrcode::render::svg::Color("#ffffff"))
            .build(),
    )
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareState {
    pub files: Vec<FileInfo>,
    pub interfaces: Vec<NetInterface>,
    pub selected_ip: Option<String>,
    pub url: Option<String>,
    pub qr_svg: Option<String>,
    pub expires_in_secs: Option<u64>,
    pub downloads: u32,
    pub expired: bool,
}

/// Arquivos soltos na janela (evento nativo de drag-drop, ver `windows::open_tool`).
pub fn on_drop(app: &AppHandle, paths: Vec<PathBuf>) {
    if let Err(err) = app.state::<Share>().add(app, paths) {
        eprintln!("share: {err}");
    }
    notify(app);
}

fn require(window: &WebviewWindow) -> Result<(), String> {
    api::require(window, "net:local-server").map(|_| ())
}

#[tauri::command]
pub async fn share_state(
    window: WebviewWindow,
    share: State<'_, Share>,
) -> Result<ShareState, String> {
    require(&window)?;
    Ok(share.state())
}

/// Seletor nativo: o JS nunca passa caminhos (fs:read só em arquivo escolhido pelo usuário).
#[tauri::command]
pub async fn share_pick_files(
    app: AppHandle,
    window: WebviewWindow,
    share: State<'_, Share>,
) -> Result<(), String> {
    require(&window)?;
    api::require(&window, "fs:read")?;
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Escolher arquivos para compartilhar")
        .blocking_pick_files();
    let paths: Vec<PathBuf> = picked
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .collect();
    share.add(&app, paths)
}

#[tauri::command]
pub async fn share_remove(
    window: WebviewWindow,
    share: State<'_, Share>,
    index: usize,
) -> Result<(), String> {
    require(&window)?;
    share.remove(index);
    Ok(())
}

#[tauri::command]
pub async fn share_select_interface(
    window: WebviewWindow,
    share: State<'_, Share>,
    ip: String,
) -> Result<(), String> {
    require(&window)?;
    share.lock().selected_ip = Some(ip);
    Ok(())
}

#[tauri::command]
pub async fn share_extend(
    app: AppHandle,
    window: WebviewWindow,
    share: State<'_, Share>,
) -> Result<(), String> {
    require(&window)?;
    share.extend(&app);
    Ok(())
}

#[tauri::command]
pub async fn share_stop(window: WebviewWindow, share: State<'_, Share>) -> Result<(), String> {
    require(&window)?;
    share.stop();
    Ok(())
}

/// Só no build de e2e (`--features e2e`): adiciona caminhos sem o seletor nativo.
#[tauri::command]
pub async fn share_add_paths(
    app: AppHandle,
    window: WebviewWindow,
    share: State<'_, Share>,
    paths: Vec<String>,
) -> Result<(), String> {
    require(&window)?;
    #[cfg(feature = "e2e")]
    {
        let result = share.add(&app, paths.into_iter().map(PathBuf::from).collect());
        notify(&app);
        result
    }
    #[cfg(not(feature = "e2e"))]
    {
        let _ = (app, share, paths);
        Err("comando disponível só no build de testes".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = "abc123";

    #[test]
    fn routes_need_the_token() {
        assert_eq!(route("GET", "/abc123/", T, 2), Route::Index);
        assert_eq!(route("GET", "/abc123", T, 2), Route::Index);
        assert_eq!(route("GET", "/abc123/1/foto.png", T, 2), Route::File(1));
        assert_eq!(route("GET", "/abc123/0?x=1", T, 2), Route::File(0));
        assert_eq!(route("GET", "/abc123/2/x", T, 2), Route::NotFound);
        assert_eq!(route("GET", "/abc1234/", T, 2), Route::NotFound);
        assert_eq!(route("GET", "/", T, 2), Route::NotFound);
        assert_eq!(route("GET", "/outro/0", T, 2), Route::NotFound);
        assert_eq!(route("POST", "/abc123/0", T, 2), Route::BadMethod);
        assert_eq!(route("POST", "/nope", T, 2), Route::NotFound);
    }

    #[test]
    fn content_disposition_keeps_utf8_and_sanitizes_fallback() {
        let h = content_disposition("relatório \"final\".pdf");
        assert!(h.contains("filename=\"relat_rio _final_.pdf\""), "{h}");
        assert!(
            h.contains("filename*=UTF-8''relat%C3%B3rio%20%22final%22.pdf"),
            "{h}"
        );
    }

    #[test]
    fn index_escapes_names() {
        let files = vec![SharedFile {
            path: PathBuf::from("x"),
            name: "<script>.txt".into(),
            size: 2048,
        }];
        let html = index_html(T, &files);
        assert!(html.contains("&lt;script&gt;.txt"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("2,0 KB"));
    }

    #[test]
    fn human_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1,5 KB");
        assert_eq!(human_size(5 * 1024 * 1024), "5,0 MB");
    }

    #[test]
    fn interfaces_rank_lan_first_and_drop_loopback() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        let ranked = rank_interfaces(vec![
            ("Loopback".into(), ip("127.0.0.1")),
            ("Cisco AnyConnect".into(), ip("10.8.0.5")),
            ("vEthernet (WSL)".into(), ip("172.20.0.1")),
            ("Wi-Fi".into(), ip("192.168.0.42")),
            ("Wi-Fi".into(), ip("169.254.1.1")),
            ("Ethernet".into(), ip("fe80::1")),
        ]);
        let ips: Vec<&str> = ranked.iter().map(|i| i.ip.as_str()).collect();
        assert_eq!(ips, ["192.168.0.42", "10.8.0.5", "172.20.0.1"]);
        assert!(ranked[0].recommended);
        assert!(!ranked[1].recommended);
    }

    #[test]
    fn qr_is_svg() {
        let svg = qr_svg("http://192.168.0.42:5000/abc/").unwrap();
        assert!(svg.starts_with("<?xml") || svg.starts_with("<svg"));
    }

    /// Servidor de verdade em loopback: lista, baixa e recusa token errado.
    #[test]
    fn serves_index_and_file_over_http() {
        let dir = std::env::temp_dir().join(format!("ocs-share-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("olá.txt");
        std::fs::write(&path, b"conteudo de teste").unwrap();
        let files = Arc::new(RwLock::new(vec![SharedFile {
            path,
            name: "olá.txt".into(),
            size: 17,
        }]));

        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server_files = files.clone();
        thread::spawn(move || {
            for stream in listener.incoming().take(3) {
                let _ = serve(stream.unwrap(), T, &server_files);
            }
        });

        let get = |path: &str| {
            let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
            write!(s, "GET {path} HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        };
        let index = get("/abc123/");
        assert!(index.starts_with("HTTP/1.1 200"), "{index}");
        assert!(index.contains("olá.txt"));
        let file = get("/abc123/0/ol%C3%A1.txt");
        assert!(file.starts_with("HTTP/1.1 200"));
        assert!(file.ends_with("conteudo de teste"));
        assert!(get("/errado/0").starts_with("HTTP/1.1 404"));
    }
}
