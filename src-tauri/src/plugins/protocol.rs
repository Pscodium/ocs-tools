//! Protocolo `plugin://` (no Windows: `http://plugin.localhost/<id>/...`).
//! Serve só arquivos de dentro da pasta do plugin, com CSP que bloqueia rede
//! externa, e o SDK em `/__sdk/ocs.js`. Origem separada da UI do app.

use tauri::{
    http::{header, Request, Response, StatusCode},
    Manager, Runtime, UriSchemeContext,
};

use super::resolve_asset;
use crate::core::registry::{Registry, Source};

pub const SCHEME: &str = "plugin";

/// O SDK é servido pelo app: plugins não precisam empacotar e sempre casam com a versão.
const SDK_JS: &str = include_str!("../../../ui/sdk/ocs.js");

/// Sem rede externa (`connect-src` só IPC), sem frames, sem scripts de fora.
const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
img-src 'self' data: blob:; font-src 'self' data:; connect-src ipc: http://ipc.localhost; \
frame-src 'none'; object-src 'none'; base-uri 'none'";

fn content_type(path: &str) -> &'static str {
    let ext = path
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

fn response(status: StatusCode, mime: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, mime)
        .header("Content-Security-Policy", CSP)
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .unwrap_or_default()
}

fn not_found() -> Response<Vec<u8>> {
    response(StatusCode::NOT_FOUND, "text/plain", b"not found".to_vec())
}

pub fn handle<R: Runtime>(
    ctx: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let path = request.uri().path();
    if path == "/__sdk/ocs.js" {
        return response(
            StatusCode::OK,
            content_type("x.js"),
            SDK_JS.as_bytes().to_vec(),
        );
    }
    let mut parts = path.trim_start_matches('/').splitn(2, '/');
    let (Some(tool_id), rest) = (parts.next(), parts.next()) else {
        return not_found();
    };
    let rest = match rest {
        None | Some("") => "index.html",
        Some(r) => r,
    };
    let rest = percent_decode(rest);

    let registry = ctx.app_handle().state::<Registry>();
    let Some(Source::Plugin(dir)) = registry.tool(tool_id).map(|t| t.source) else {
        return not_found();
    };
    match resolve_asset(&dir, &rest).and_then(|p| std::fs::read(p).ok()) {
        Some(body) => response(StatusCode::OK, content_type(&rest), body),
        None => not_found(),
    }
}

/// `%20` → espaço etc. Bytes inválidos ficam como estão.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = |c: u8| (c as char).to_digit(16);
            if let (Some(h), Some(l)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_percent_sequences() {
        assert_eq!(percent_decode("img/minha%20foto.png"), "img/minha foto.png");
        assert_eq!(percent_decode("a%2"), "a%2");
        assert_eq!(percent_decode("%C3%A1"), "á");
    }

    #[test]
    fn mime_types() {
        assert!(content_type("index.html").starts_with("text/html"));
        assert!(content_type("a/b.JS").starts_with("text/javascript"));
        assert_eq!(content_type("x.bin"), "application/octet-stream");
    }
}
