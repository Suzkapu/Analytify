pub fn route(path: &str) -> Option<&str> {
    let path = path.split('?').next()?.strip_prefix('/')?;
    match path {
        "" | "callback" => Some("index.html"),
        "index.html" | "app.webmanifest" | "symbol.svg" | "startup.svg" | "wordmark.svg"
        | "stats.css" | "worker.js" => Some(path),
        s if s.starts_with("pkg/")
            && s.split('/').all(|segment| {
                !segment.is_empty()
                    && !segment.starts_with('.')
                    && segment
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            }) =>
        {
            Some(s)
        }
        _ => None,
    }
}

#[cfg(not(test))]
#[cfg(not(target_os = "android"))]
pub fn run() -> std::io::Result<()> {
    use std::net::TcpListener;
    serve(TcpListener::bind("127.0.0.1:4200")?)
}

#[cfg(not(test))]
pub fn serve(server: std::net::TcpListener) -> std::io::Result<()> {
    use std::{
        io::{BufRead, BufReader, Read, Write},
        time::Duration,
    };
    #[cfg(not(target_os = "android"))]
    {
        let url = "http://127.0.0.1:4200/";
        println!("Analytify is available at {url}. Close this process to exit.");
        if !std::env::args().any(|a| a == "--serve") {
            #[cfg(target_os = "windows")]
            let _ = std::process::Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", url])
                .spawn();
            #[cfg(target_os = "linux")]
            let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        }
    }
    for mut stream in server.incoming().flatten() {
        stream.set_read_timeout(Some(Duration::from_secs(4)))?;
        std::thread::spawn(move || -> std::io::Result<()> {
            let mut lines = BufReader::new((&stream).take(16384)).lines();
            let first = lines.next().transpose()?.unwrap_or_default();
            let host = lines
                .map_while(Result::ok)
                .take_while(|line| !line.is_empty())
                .any(|line| line.eq_ignore_ascii_case("host: 127.0.0.1:4200"));
            let path = first
                .strip_prefix("GET ")
                .and_then(|v| v.split_whitespace().next())
                .and_then(route);
            let Some(file) = path.filter(|_| host) else {
                return write!(
                    stream,
                    "HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n"
                );
            };
            #[cfg(feature = "bundle")]
            let bytes = embedded(file);
            #[cfg(not(feature = "bundle"))]
            let bytes = std::fs::read(std::path::Path::new("public").join(file)).ok();
            let Some(data) = bytes else {
                return write!(
                    stream,
                    "HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n"
                );
            };
            let mime = match file.rsplit('.').next().unwrap() {
                "wasm" => "application/wasm",
                "js" => "text/javascript",
                "css" => "text/css",
                "svg" => "image/svg+xml",
                "webmanifest" => "application/manifest+json",
                _ => "text/html; charset=utf-8",
            };
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; connect-src 'self' https://accounts.spotify.com https://api.spotify.com; img-src 'self' https://i.scdn.co; frame-ancestors 'none'\r\nConnection: close\r\n\r\n",data.len())?;
            stream.write_all(data.as_ref())
        });
    }
    Ok(())
}

#[cfg(all(feature = "bundle", not(test)))]
include!(concat!(env!("OUT_DIR"), "/embed.rs"));
