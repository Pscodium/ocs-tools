//! ocs-receive: o inverso do share. Um servidor HTTP na LAN (std::net, mesmo
//! modelo do ADR 0010) mostra uma página de envio para o celular; os arquivos
//! chegam por `PUT` e são gravados na pasta escolhida. O servidor só existe com
//! a janela aberta e cai ao fechar ou no timeout (ADR 0016).

use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader, Read},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard,
    },
    thread,
    time::Instant,
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use super::share::{
    html_escape, qr_svg, rank_interfaces, respond, timeout, NetInterface, MAX_HEADERS, MAX_LINE,
    READ_TIMEOUT, WRITE_TIMEOUT,
};
use crate::{
    api,
    api::fs::safe_name,
    core::{settings::SettingsState, windows},
    platform,
};

pub const TOOL_ID: &str = "dev.ocs.receive";
pub const CHANGED_EVENT: &str = "receive-changed";
/// Limite por arquivo recebido.
const MAX_FILE: u64 = 8 * 1024 * 1024 * 1024;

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
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let _ = TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(500));
        self.timer.unpark();
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Received {
    pub name: String,
    pub size: u64,
}

#[derive(Default)]
struct Inner {
    server: Option<Server>,
    received: Arc<Mutex<Vec<Received>>>,
    selected_ip: Option<String>,
    expired: bool,
}

/// Estado do receive. Em idle: nenhum servidor/thread e lista vazia.
#[derive(Default)]
pub struct Receive(Mutex<Inner>);

impl Receive {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Sobe o servidor se ainda não estiver no ar (idempotente).
    pub fn start(&self, app: &AppHandle) -> Result<(), String> {
        let mut inner = self.lock();
        if inner.server.is_none() {
            inner.server = Some(
                start(app, inner.received.clone())
                    .map_err(|e| format!("não foi possível iniciar o servidor: {e}"))?,
            );
            inner.expired = false;
        }
        Ok(())
    }

    /// Chamado ao fechar a janela.
    pub fn stop(&self) {
        let mut inner = self.lock();
        inner.server = None;
        inner
            .received
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        inner.expired = false;
    }

    fn expire(&self) {
        let mut inner = self.lock();
        inner.server = None;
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

    fn state(&self, app: &AppHandle) -> ReceiveState {
        let inner = self.lock();
        let received = inner
            .received
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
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
        ReceiveState {
            qr_svg: url.as_deref().and_then(qr_svg),
            url,
            interfaces,
            selected_ip: selected,
            expires_in_secs,
            folder: dest_dir(app)
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            received,
            expired: inner.expired,
        }
    }
}

/// Pasta de destino: a escolhida nas settings ou Downloads.
fn dest_dir(app: &AppHandle) -> Result<PathBuf, String> {
    if let Some(dir) = app.state::<SettingsState>().get().receive_dir {
        return Ok(PathBuf::from(dir));
    }
    app.path().download_dir().map_err(|e| e.to_string())
}

fn notify(app: &AppHandle) {
    let _ = app.emit_to(windows::tool_label(TOOL_ID), CHANGED_EVENT, ());
}

fn start(app: &AppHandle, received: Arc<Mutex<Vec<Received>>>) -> io::Result<Server> {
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
            .name("receive-accept".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let (token, received, app) = (token.clone(), received.clone(), app.clone());
                    thread::spawn(move || {
                        let Ok(dir) = dest_dir(&app) else { return };
                        if let Ok(Some(file)) = serve(stream, &token, &dir) {
                            received
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .push(file);
                            // Cada envio renova o prazo: ainda tem gente usando.
                            app.state::<Receive>().extend(&app);
                            notify(&app);
                        }
                    });
                }
            })?;
    }

    let timer = {
        let (stop, deadline, app) = (stop.clone(), deadline.clone(), app.clone());
        thread::Builder::new()
            .name("receive-timer".into())
            .spawn(move || loop {
                // Dorme até o prazo (sem polling); `extend` e o `Drop` acordam antes.
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let due = *deadline.lock().unwrap_or_else(|e| e.into_inner());
                let now = Instant::now();
                if now >= due {
                    app.state::<Receive>().expire();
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
    Page,
    Upload(String),
    NotFound,
    BadMethod,
}

/// `GET /<token>/` = página; `PUT /<token>/upload?name=<nome>` = envio.
fn route(method: &str, target: &str, token: &str) -> Route {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let Some(rest) = path.strip_prefix('/').and_then(|p| p.strip_prefix(token)) else {
        return Route::NotFound;
    };
    match (method, rest) {
        ("GET", "" | "/") => Route::Page,
        ("PUT", "/upload") => {
            let name = query
                .split('&')
                .find_map(|kv| kv.strip_prefix("name="))
                .map(pct_decode)
                .unwrap_or_default();
            Route::Upload(safe_name(&name))
        }
        (_, "" | "/" | "/upload") => Route::BadMethod,
        _ => Route::NotFound,
    }
}

fn pct_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                if let Some(b) = s
                    .get(i + 1..i + 3)
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    out.push(b);
                    i += 3;
                    continue;
                }
                out.push(b'%');
            }
            b'+' => out.push(b' '),
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `nome.ext`, `nome (1).ext`, `nome (2).ext`… o primeiro que não existe.
fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (name, String::new()),
    };
    (1..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

/// Atende uma conexão. `Ok(Some(_))` = um arquivo foi recebido por inteiro.
fn serve(mut stream: TcpStream, token: &str, dir: &Path) -> io::Result<Option<Received>> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    (&mut reader).take(MAX_LINE).read_line(&mut request)?;
    let mut length: Option<u64> = None;
    for _ in 0..MAX_HEADERS {
        let mut header = String::new();
        let n = (&mut reader).take(MAX_LINE).read_line(&mut header)?;
        if n == 0 || header == "\r\n" || header == "\n" {
            break;
        }
        if let Some((k, v)) = header.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                length = v.trim().parse().ok();
            }
        }
    }
    let mut parts = request.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let text = "text/plain; charset=utf-8";

    match route(method, target, token) {
        Route::Page => {
            respond(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                page_html().as_bytes(),
            )?;
            Ok(None)
        }
        Route::Upload(name) => {
            let Some(len) = length.filter(|&l| l <= MAX_FILE) else {
                respond(&mut stream, "411 Length Required", text, b"")?;
                return Ok(None);
            };
            fs::create_dir_all(dir)?;
            let target = unique_path(dir, &name);
            let part = target.with_file_name(format!(
                ".{}.part",
                target.file_name().unwrap_or_default().to_string_lossy()
            ));
            // Lê do mesmo BufReader: parte do corpo pode já estar no buffer.
            let copied = File::create(&part)
                .and_then(|mut f| io::copy(&mut (&mut reader).take(len), &mut f));
            match copied {
                Ok(n) if n == len => {
                    fs::rename(&part, &target)?;
                    let final_name = target
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    respond(&mut stream, "200 OK", text, final_name.as_bytes())?;
                    Ok(Some(Received {
                        name: final_name,
                        size: len,
                    }))
                }
                _ => {
                    let _ = fs::remove_file(&part);
                    let _ = respond(
                        &mut stream,
                        "400 Bad Request",
                        text,
                        "Envio incompleto.".as_bytes(),
                    );
                    Ok(None)
                }
            }
        }
        Route::NotFound => {
            respond(
                &mut stream,
                "404 Not Found",
                text,
                "Link inválido ou expirado.".as_bytes(),
            )?;
            Ok(None)
        }
        Route::BadMethod => {
            respond(&mut stream, "405 Method Not Allowed", text, b"")?;
            Ok(None)
        }
    }
}

/// Página aberta no celular. URLs relativas: funciona com o token no caminho.
fn page_html() -> String {
    let title = html_escape("Enviar para o PC");
    format!(
        r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>
<style>body{{font:16px system-ui,sans-serif;margin:0;padding:24px;background:#1b1c1f;color:#e8e8ea}}
h1{{font-size:18px}}label{{display:block;padding:28px;border:2px dashed #3a3d44;border-radius:12px;text-align:center;color:#8b8d93}}
input{{display:none}}ul{{list-style:none;padding:0}}li{{padding:12px;margin:8px 0;border:1px solid #2e3035;border-radius:8px;word-break:break-all}}
progress{{width:100%}}.ok{{color:#4ec98a}}.err{{color:#ff6b6b}}</style></head><body>
<h1>{title}</h1><label>Toque para escolher arquivos<input id="f" type="file" multiple></label><ul id="l"></ul>
<script>
const list=document.getElementById("l");
document.getElementById("f").onchange=async e=>{{for(const file of e.target.files){{await send(file)}}e.target.value=""}};
function send(file){{return new Promise(done=>{{
const li=document.createElement("li");li.textContent=file.name;const bar=document.createElement("progress");li.append(bar);list.prepend(li);
const x=new XMLHttpRequest();x.open("PUT","upload?name="+encodeURIComponent(file.name));
x.upload.onprogress=p=>{{if(p.lengthComputable){{bar.max=p.total;bar.value=p.loaded}}}};
x.onload=()=>{{bar.remove();const s=document.createElement("div");s.className=x.status==200?"ok":"err";s.textContent=x.status==200?"Enviado ✓":"Falhou ("+x.status+")";li.append(s);done()}};
x.onerror=()=>{{bar.remove();const s=document.createElement("div");s.className="err";s.textContent="Sem conexão com o PC";li.append(s);done()}};
x.send(file)}})}}
</script></body></html>"#
    )
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiveState {
    pub url: Option<String>,
    pub qr_svg: Option<String>,
    pub interfaces: Vec<NetInterface>,
    pub selected_ip: Option<String>,
    pub expires_in_secs: Option<u64>,
    pub folder: String,
    pub received: Vec<Received>,
    pub expired: bool,
}

fn require(window: &WebviewWindow) -> Result<(), String> {
    if api::require(window, "net:local-server")? != TOOL_ID {
        return Err("comando restrito ao ocs-receive".into());
    }
    api::require(window, "fs:write").map(|_| ())
}

#[tauri::command]
pub async fn receive_start(
    app: AppHandle,
    window: WebviewWindow,
    receive: State<'_, Receive>,
) -> Result<ReceiveState, String> {
    require(&window)?;
    receive.start(&app)?;
    Ok(receive.state(&app))
}

#[tauri::command]
pub async fn receive_state(
    app: AppHandle,
    window: WebviewWindow,
    receive: State<'_, Receive>,
) -> Result<ReceiveState, String> {
    require(&window)?;
    Ok(receive.state(&app))
}

#[tauri::command]
pub async fn receive_select_interface(
    window: WebviewWindow,
    receive: State<'_, Receive>,
    ip: String,
) -> Result<(), String> {
    require(&window)?;
    receive.lock().selected_ip = Some(ip);
    Ok(())
}

#[tauri::command]
pub async fn receive_extend(
    app: AppHandle,
    window: WebviewWindow,
    receive: State<'_, Receive>,
) -> Result<(), String> {
    require(&window)?;
    receive.extend(&app);
    Ok(())
}

/// Seletor nativo de pasta; a escolha fica nas settings.
#[tauri::command]
pub async fn receive_pick_folder(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    require(&window)?;
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_title("Onde salvar os arquivos recebidos")
        .blocking_pick_folder();
    if let Some(dir) = picked.and_then(|p| p.into_path().ok()) {
        app.state::<SettingsState>()
            .update(|s| s.receive_dir = Some(dir.display().to_string()))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn receive_open_folder(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    require(&window)?;
    let dir = dest_dir(&app)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    platform::reveal_in_file_manager(&dir).map_err(|e| e.to_string())
}

/// Só no build de e2e: troca a pasta de destino sem o seletor nativo.
#[tauri::command]
pub async fn receive_set_folder(
    app: AppHandle,
    window: WebviewWindow,
    path: String,
) -> Result<(), String> {
    require(&window)?;
    #[cfg(feature = "e2e")]
    return app
        .state::<SettingsState>()
        .update(|s| s.receive_dir = Some(path))
        .map_err(|e| e.to_string());
    #[cfg(not(feature = "e2e"))]
    {
        let _ = (app, path);
        Err("comando disponível só no build de testes".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = "abc123";

    #[test]
    fn routes_need_the_token() {
        assert_eq!(route("GET", "/abc123/", T), Route::Page);
        assert_eq!(route("GET", "/abc123", T), Route::Page);
        assert_eq!(
            route("PUT", "/abc123/upload?name=f%C3%A9rias%20(1).jpg", T),
            Route::Upload("férias (1).jpg".into())
        );
        assert_eq!(
            route("PUT", "/abc123/upload?name=..%5C..%5Cboot.ini", T),
            Route::Upload("boot.ini".into())
        );
        assert_eq!(
            route("PUT", "/abc123/upload", T),
            Route::Upload("arquivo".into())
        );
        assert_eq!(route("GET", "/abc123/upload", T), Route::BadMethod);
        assert_eq!(route("PUT", "/outro/upload?name=x", T), Route::NotFound);
        assert_eq!(route("GET", "/abc1234/", T), Route::NotFound);
    }

    #[test]
    fn unique_names_do_not_overwrite() {
        let dir = std::env::temp_dir().join(format!("ocs-receive-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(unique_path(&dir, "a.txt"), dir.join("a.txt"));
        fs::write(dir.join("a.txt"), "1").unwrap();
        fs::write(dir.join("a (1).txt"), "2").unwrap();
        assert_eq!(unique_path(&dir, "a.txt"), dir.join("a (2).txt"));
        fs::write(dir.join("LEIAME"), "").unwrap();
        assert_eq!(unique_path(&dir, "LEIAME"), dir.join("LEIAME (1)"));
        fs::remove_dir_all(&dir).unwrap();
    }
}
