
use ara1567::grafico::chart_svg;
use ara1567::nucleo::{audit, demo, parse_tracks, summary_json, Summary};
use ara1567::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1567 — Caderno de Direitos Musicais (demo, 2026-12-18)",
        "es" => "ARA 1567 — Cuaderno de Derechos Musicales (demo, 2026-12-18)",
        _ => "ARA 1567 — Music Rights Notebook (demo, 2026-12-18)",
    };
    println!("{}", title);
    for it in &s.items {
        let flags = if it.flags.is_empty() { String::new() }
            else { format!("  [{}]", it.flags.join(", ")) };
        println!("- {}  score {}  {}  est. {}{}", it.name, it.score, it.status,
            it.estimated_royalty, flags);
    }
    println!("{} items · average {} · flagged {} · top {} · total estimated {}",
        s.count, s.average_score, s.flagged, s.top, s.total_estimated);
    println!("next: {}", s.recommendations.join(", "));
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:15670").expect("bind 127.0.0.1:15670");
    println!("ARA 1567 Music Rights Notebook at http://127.0.0.1:15670/ (local only)");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1567\",\"porta\":15670}");
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &summary_json(&demo()));
        } else if first.starts_with("POST /api/audit") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_tracks(body).and_then(|t| audit(&t)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}",
                        ara1567::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json",
                "{\"ok\":false,\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let as_json = args.iter().any(|a| a == "--json");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let emit = |s: &Summary| {
        if as_json { println!("{}", summary_json(s)); } else { show(s, lang); }
    };
    match cmd {
        "--version" | "version" => println!("ara1567 1.0.0"),
        "help" | "--help" => println!(
            "ARA 1567 · Music Rights Notebook 1.0.0\nUsage: ./bin/ara1567 demo|audit <file.json>|grafico [out.svg]|serve|--version [--lang en|pt|es] [--json]\nLocal only at http://127.0.0.1:15670/"),
        "demo" => emit(&demo()),
        "audit" => {
            let path = match args.get(1) {
                Some(p) => p,
                None => { eprintln!("usage: ara1567 audit exemplo/tracks.json"); std::process::exit(2); }
            };
            let raw = match std::fs::read_to_string(path) {
                Ok(r) => r,
                Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
            };
            match parse_tracks(&raw).and_then(|t| audit(&t)) {
                Ok(s) => emit(&s),
                Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("unknown command: {}", cmd);
            std::process::exit(2);
        }
    }
}
