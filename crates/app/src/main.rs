use savesweep_core::{build_script, Language, Settings};
use std::io::{Read, Write};
use std::net::TcpListener;

const UI: &str = include_str!("../../../ui/index.html");
const MOCK: &str = include_str!("../../../ui/mock.html");
const LOGO: &str = include_str!("../../../assets/logo.svg");

fn param(q: &str, key: &str) -> Option<String> {
    q.split('&').find_map(|p| p.strip_prefix(&format!("{key}=")).map(|v| v.to_string()))
}

fn main() {
    let port: u16 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(47821);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("local port cannot be opened");
    println!("SaveSweep running at http://127.0.0.1:{port}  (Ctrl+C to stop)");
    println!("Local only. No password, cookie, or token is ever requested.");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
            let (ctype, body) = if path.starts_with("/script") {
                let q = path.split('?').nth(1).unwrap_or("");
                let settings = Settings {
                    limit: param(q, "limit").and_then(|v| v.parse().ok()).unwrap_or(20),
                    delay_min_ms: param(q, "min").and_then(|v| v.parse().ok()).unwrap_or(2500),
                    delay_max_ms: param(q, "max").and_then(|v| v.parse().ok()).unwrap_or(4500),
                    dry_run: param(q, "dry").map(|v| v != "0").unwrap_or(true),
                    language: Language::from_code(&param(q, "lang").unwrap_or_default()),
                };
                match settings.validate() {
                    Ok(()) => ("text/plain; charset=utf-8", build_script(&settings)),
                    Err(e) => {
                        let prefix = match settings.language {
                            Language::English => "Settings rejected",
                            Language::Indonesian => "Pengaturan ditolak",
                        };
                        ("text/plain; charset=utf-8", format!("// {prefix}: {e}"))
                    }
                }
            } else if path.starts_with("/mock") {
                ("text/html; charset=utf-8", MOCK.to_string())
            } else if path.starts_with("/logo.svg") {
                ("image/svg+xml", LOGO.to_string())
            } else {
                ("text/html; charset=utf-8", UI.to_string())
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nContent-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self' blob:\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
