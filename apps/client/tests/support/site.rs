//! Serve only the built client on a fresh loopback port. Unknown page routes load the shell, and
//! like on the real server so do files that are gone.
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread,
    time::Duration,
};

// Same script, style and WebAssembly restrictions as production. Of the other addresses only Spotify's
// own, no database.
const POLICY: &str = "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; \
    script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; font-src 'self' data:; \
    img-src 'self' data: blob: https://*.scdn.co; media-src 'self' blob:; worker-src 'self' blob:; manifest-src 'self'; \
    connect-src 'self' https://accounts.spotify.com https://api.spotify.com; \
    form-action 'self' https://accounts.spotify.com; upgrade-insecure-requests";

/// What the server answers with. A test can switch it while the browser is open.
#[derive(Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum Release {
    Current,
    /// The next version. Its files have other names and the current ones are gone.
    Next,
    /// The next version while one of its files is missing.
    Broken,
    /// The app before this one, with a worker that answers from its own storage.
    Previous,
    /// Nobody answers.
    Down,
}

#[derive(Clone)]
pub struct Site {
    pub origin: String,
    release: Arc<AtomicU8>,
}

impl Site {
    pub fn publish(&self, release: Release) {
        self.release.store(release as u8, Ordering::SeqCst);
    }

    /// The name of the computer that answers.
    pub fn host(&self) -> &str {
        let address = self.origin.rsplit('/').next().unwrap();
        address.split(':').next().unwrap()
    }
}

/// Where `dx build` puts the website.
pub const WEBSITE: &str = "analytify-client/release";

/// The website that is already online if `WEBSITE` names it, otherwise the local build.
pub fn website() -> Site {
    match std::env::var("WEBSITE") {
        Ok(origin) => Site {
            origin,
            release: Arc::default(),
        },
        Err(_) => serve(WEBSITE),
    }
}

/// Serves what `dx build` wrote for this target.
pub fn serve(target: &str) -> Site {
    let builds = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/dx");
    let root = builds.join(target).join("web/public");
    assert!(
        root.join("index.html").is_file(),
        "build {target} first, see docs/how-to/development-setup.md"
    );
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let site = Site {
        origin: format!("http://{}", listener.local_addr().unwrap()),
        release: Arc::default(),
    };
    let release = site.release.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (root, release) = (root.clone(), release.clone());
            // Chrome also opens connections that it doesn't use yet. They must not hold up others.
            thread::spawn(move || respond(stream, &root, &release));
        }
    });
    site
}

const PREVIOUS_WORKER: &str = r#"
self.addEventListener("install", e => e.waitUntil(caches.open("ngsw:/:db").then(c => c.add("/")).then(() => self.skipWaiting())));
self.addEventListener("activate", e => e.waitUntil(self.clients.claim()));
self.addEventListener("fetch", e => { if (e.request.mode === "navigate") e.respondWith(caches.match("/")); });"#;

fn respond(mut socket: TcpStream, root: &Path, release: &AtomicU8) -> std::io::Result<()> {
    if release.load(Ordering::SeqCst) == Release::Down as u8 {
        return Ok(());
    }
    socket.set_read_timeout(Some(Duration::from_secs(20)))?;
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
    // The release can change between the connection and the request.
    let release = release.load(Ordering::SeqCst);
    let is = |other: Release| release == other as u8;
    if is(Release::Down) {
        return Ok(());
    }
    let next = is(Release::Next) || is(Release::Broken);
    // Only the names in the texts differ between the two versions.
    let (current_name, next_name) = ("assets/analytify-client", "assets/next-client");
    let known = path.trim_start_matches('/').replace("./", "");
    let file = if next {
        known.replace(next_name, current_name)
    } else {
        known.clone()
    };
    let gone = known.contains("..")
        || (next && known.starts_with(current_name))
        || (is(Release::Broken) && known.ends_with(".wasm"))
        || !root.join(&file).is_file();
    let file = if gone { "index.html" } else { &file };
    let mime = match file.rsplit('.').next().unwrap() {
        "wasm" => "application/wasm",
        "js" => "text/javascript",
        "json" => "application/json",
        "png" => "image/png",
        _ => "text/html; charset=utf-8",
    };
    let mut body = fs::read(root.join(file))?;
    if is(Release::Previous) {
        body = match file {
            "ngsw-worker.js" => PREVIOUS_WORKER.into(),
            _ => b"<!doctype html><title>Previous</title><h1>Previous app</h1>".to_vec(),
        };
    } else if next && mime.starts_with("text/") {
        body = String::from_utf8(body)
            .unwrap()
            .replace(current_name, next_name)
            .replace("<head>", "<head><meta name=\"next\">")
            .into();
    }
    write!(
        socket,
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Security-Policy: {POLICY}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    socket.write_all(&body)
}

#[test]
fn only_the_host_of_the_website_is_reachable() {
    let site = |origin: &str| Site {
        origin: origin.into(),
        release: Arc::default(),
    };
    assert_eq!(site("http://127.0.0.1:4711").host(), "127.0.0.1");
    assert_eq!(site("https://example.org").host(), "example.org");
}
