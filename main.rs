//! A simple multi-threaded HTTP server using only the Rust standard library.
//!
//! Routes:
//!   GET  /          -> HTML home page
//!   GET  /hello     -> plain-text greeting (optional ?name=Foo)
//!   GET  /time      -> JSON with the current Unix timestamp
//!   POST /echo      -> echoes the request body back
//!   anything else   -> 404

use std::collections::HashMap;
use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_BODY: usize = 1024 * 1024; // 1 MiB

struct Request {
    method: String,
    path: String,
    query: HashMap<String, String>,
    body: Vec<u8>,
}

struct Response {
    status: u16,
    reason: &'static str,
    content_type: &'static str,
    body: Vec<u8>,
}

impl Response {
    fn new(status: u16, reason: &'static str, content_type: &'static str, body: impl Into<Vec<u8>>) -> Self {
        Response { status, reason, content_type, body: body.into() }
    }

    fn write_to(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        let head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len()
        );
        stream.write_all(head.as_bytes())?;
        stream.write_all(&self.body)?;
        stream.flush()
    }
}

fn main() -> std::io::Result<()> {
    let addr = env::args()
        .nth(1)
        .unwrap_or_else(|| env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:7878".to_string()));

    let listener = TcpListener::bind(&addr)?;
    println!("Listening on http://{addr}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // One thread per connection keeps the code simple.
                thread::spawn(move || {
                    if let Err(e) = handle_connection(stream) {
                        eprintln!("connection error: {e}");
                    }
                });
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;

    let response = match parse_request(&stream) {
        Ok(req) => {
            println!("{} {}", req.method, req.path);
            route(&req)
        }
        Err(msg) => Response::new(400, "Bad Request", "text/plain; charset=utf-8", msg),
    };

    response.write_to(&mut stream)
}

fn parse_request(stream: &TcpStream) -> Result<Request, String> {
    let mut reader = BufReader::new(stream);

    // Request line: METHOD TARGET HTTP/1.1
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    let mut parts = line.split_whitespace();
    let method = parts.next().ok_or("empty request")?.to_string();
    let target = parts.next().ok_or("missing request target")?;

    let (path, query_str) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q),
        None => (target.to_string(), ""),
    };

    // Headers: we only care about Content-Length.
    let mut content_length = 0usize;
    loop {
        let mut header = String::new();
        let n = reader.read_line(&mut header).map_err(|e| e.to_string())?;
        if n == 0 || header == "\r\n" || header == "\n" {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().map_err(|_| "bad Content-Length")?;
            }
        }
    }

    if content_length > MAX_BODY {
        return Err("request body too large".to_string());
    }

    let mut body = vec![0u8; content_length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;

    Ok(Request { method, path, query: parse_query(query_str), body })
}

fn parse_query(q: &str) -> HashMap<String, String> {
    q.split('&')
        .filter(|s| !s.is_empty())
        .map(|pair| match pair.split_once('=') {
            Some((k, v)) => (url_decode(k), url_decode(v)),
            None => (url_decode(pair), String::new()),
        })
        .collect()
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn route(req: &Request) -> Response {
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => Response::new(
            200,
            "OK",
            "text/html; charset=utf-8",
            "<!doctype html><html><head><title>Rust server</title></head><body>\
             <h1>Hello from Rust!</h1>\
             <ul><li><a href=\"/hello?name=World\">/hello</a></li>\
             <li><a href=\"/time\">/time</a></li>\
             <li>POST /echo</li></ul></body></html>",
        ),
        ("GET", "/hello") => {
            let name = req.query.get("name").map(String::as_str).unwrap_or("stranger");
            Response::new(200, "OK", "text/plain; charset=utf-8", format!("Hello, {name}!\n"))
        }
        ("GET", "/time") => {
            let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            Response::new(200, "OK", "application/json", format!("{{\"unix_time\":{secs}}}\n"))
        }
        ("POST", "/echo") => Response::new(200, "OK", "application/octet-stream", req.body.clone()),
        (_, "/" | "/hello" | "/time" | "/echo") => {
            Response::new(405, "Method Not Allowed", "text/plain; charset=utf-8", "405 Method Not Allowed\n")
        }
        _ => Response::new(
            404,
            "Not Found",
            "text/html; charset=utf-8",
            format!("<h1>404 Not Found</h1><p>No route for <code>{}</code></p>", escape_html(&req.path)),
        ),
    }
}
