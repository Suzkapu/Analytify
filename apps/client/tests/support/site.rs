//! Serve only the built client on a fresh loopback port. Unknown page routes load the shell.
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    thread,
    time::Duration,
};

// Same script, style and WebAssembly restrictions as production. No remote media or database.
const POLICY: &str = "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; \
    script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; font-src 'self' data:; \
    img-src 'self' data: blob:; media-src 'self' blob:; worker-src 'self' blob:; manifest-src 'self'; \
    connect-src 'self' https://accounts.spotify.com https://api.spotify.com; \
    form-action 'self' https://accounts.spotify.com; upgrade-insecure-requests";

pub fn serve() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/dx/analytify-client/release/web/public");
    assert!(
        root.join("index.html").is_file(),
        "build the release website first"
    );
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = respond(stream, &root);
        }
    });
    origin
}

fn respond(mut socket: TcpStream, root: &Path) -> std::io::Result<()> {
    socket.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut reader = BufReader::new(&socket);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let path = line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .split('?')
        .next()
        .unwrap();
    for header in reader.lines() {
        if header?.is_empty() {
            break;
        }
    }
    let asset = path
        .strip_prefix("/assets/")
        .filter(|s| !s.contains('/') && !s.contains(".."));
    let (mime, file) = match asset {
        Some(name) if name.ends_with(".wasm") => {
            ("application/wasm", root.join("assets").join(name))
        }
        Some(name) if name.ends_with(".js") => ("text/javascript", root.join("assets").join(name)),
        _ => ("text/html; charset=utf-8", root.join("index.html")),
    };
    let body = fs::read(file)?;
    write!(
        socket,
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Security-Policy: {POLICY}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    socket.write_all(&body)
}
