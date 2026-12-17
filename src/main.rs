
use ara1023::{demo_json, grafico_svg, guardian_json, web};
use std::io::{Read, Write};
use std::net::TcpListener;
const PORT: u16 = 10230;

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:10230");
    println!("ARA 1023 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = Vec::new();
            let mut chunk = [0u8; 8192];
            loop {
                match s.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(m) => {
                        buf.extend_from_slice(&chunk[..m]);
                        let text = String::from_utf8_lossy(&buf).to_string();
                        if let Some(hend) = text.find("\r\n\r\n") {
                            let clen: usize = text[..hend].lines()
                                .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                                .unwrap_or(0);
                            if buf.len() >= hend + 4 + clen { break; }
                        }
                        if buf.len() > 1_000_000 { break; }
                    }
                }
            }
            let req = String::from_utf8_lossy(&buf).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("/");
            match (method, path) {
                ("GET", "/") => respond(&mut s, "200 OK", "text/html; charset=utf-8", web::PAGINA),
                ("GET", "/api/health") => respond(&mut s, "200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara1023\",\"porta\":10230}"),
                ("GET", "/api/demo") => respond(&mut s, "200 OK", "application/json", &demo_json()),
                ("POST", "/api/guardian") => {
                    let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                    match guardian_json(body) {
                        Ok(j) => respond(&mut s, "200 OK", "application/json", &j),
                        Err(e) => respond(&mut s, "400 Bad Request", "text/plain", &e),
                    }
                }
                _ => respond(&mut s, "404 Not Found", "text/plain", "not found"),
            }
        }
    }
}
fn pretty(j: &str) -> String { j.replace(",", ",\n  ").replace("{", "{\n  ").replace("}", "\n}") }
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1023 1.0.0"),
        "--help" | "help" => println!("ARA 1023 Air Quality Guardian\nUsage: ara1023 demo|guardian <file.json>|grafico [path]|serve|--version"),
        "demo" => println!("{}", pretty(&demo_json())),
        "guardian" => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: ara1023 guardian <file.json>"); std::process::exit(2) });
            let data = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1) });
            match guardian_json(&data) {
                Ok(j) => println!("{}", pretty(&j)),
                Err(e) => { eprintln!("{}", e); std::process::exit(1); }
            }
        }
        "grafico" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, grafico_svg()).expect("write grafico");
            println!("{}", path);
        }
        "serve" => serve(),
        other => { eprintln!("unknown command: {}", other); std::process::exit(2); }
    }
}
