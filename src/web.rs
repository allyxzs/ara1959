//! Local HTTP server (std::net only), bound to 127.0.0.1:19590.
use crate::nucleo;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = include_str!("pagina.html");
pub const PORTA: u16 = 19590;

pub fn health_json() -> String {
    "{\"ok\":true,\"agente\":\"ara1959\",\"porta\":19590}".to_string()
}

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => match nucleo::demo_result() {
            Ok(j) => (200, "application/json", j),
            Err(e) => (500, "application/json", "{\"error\":\"".to_string() + &crate::json::escape(&e) + "\"}"),
        },
        ("POST", "/api/protein") => match nucleo::run_json(body) {
            Ok(j) => (200, "application/json", j),
            Err(e) => (400, "application/json", "{\"error\":\"".to_string() + &crate::json::escape(&e) + "\"}"),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ara1959 at http://127.0.0.1:{}", PORTA);
    for stream in listener.incoming() {
        let mut s = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end = None;
        let mut content_len = 0usize;
        loop {
            match s.read(&mut chunk) {
                Ok(0) => break,
                Ok(m) => {
                    buf.extend_from_slice(&chunk[..m]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_len = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(he) = header_end {
                        if buf.len() >= he + content_len { break; }
                    }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
        let (status, ctype, payload) = handle(method, path, body);
        let reason = match status { 200 => "OK", 400 => "Bad Request", 404 => "Not Found", _ => "Error" };
        let resp = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status, reason, ctype, payload.len(), payload
        );
        let _ = s.write_all(resp.as_bytes());
    }
    Ok(())
}
