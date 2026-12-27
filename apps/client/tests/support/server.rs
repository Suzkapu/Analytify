//! The real server for sync and collecting on this computer, next to a stand-in for Spotify.

use serde_json::json;
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

pub struct Server {
    running: Child,
    pub address: String,
    data: PathBuf,
    /// How often it asked for plays.
    pub asked: Arc<AtomicUsize>,
}

impl Server {
    /// Starts with what the previous Analytify saved, one JSON value on each line.
    pub fn start(old: &str) -> Self {
        static NUMBER: AtomicUsize = AtomicUsize::new(0);
        let number = NUMBER.fetch_add(1, Ordering::SeqCst);
        let name = format!("analytify-online-{}-{number}", std::process::id());
        let data = std::env::temp_dir().join(name);
        let asked = Arc::default();
        let spotify = stand_in(&asked);
        let program = || {
            let built = "../../target/debug/analytify-server";
            let mut program = Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join(built));
            program
                .env("ANALYTIFY_DATA", &data)
                .env("ANALYTIFY_LISTEN", "127.0.0.1:0")
                .env("ANALYTIFY_SPOTIFY", &spotify)
                .env("NO_PROXY", "127.0.0.1")
                .stderr(Stdio::piped());
            program
        };
        if !old.is_empty() {
            let mut import = program();
            let import = import.args(["import", "-"]).stdin(Stdio::piped()).spawn();
            let mut import = import.expect("build it, see docs/how-to/development-setup.md");
            let mut input = import.stdin.take().unwrap();
            input.write_all(old.as_bytes()).unwrap();
            drop(input);
            assert!(import.wait().unwrap().success());
        }

        let mut running = program().spawn().unwrap();
        let mut words = BufReader::new(running.stderr.take().unwrap());
        let mut line = String::new();
        words.read_line(&mut line).unwrap();
        thread::spawn(move || std::io::copy(&mut words, &mut std::io::sink()));
        Self {
            running,
            address: line.trim().rsplit(' ').next().unwrap().into(),
            data,
            asked,
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.running.kill();
        let _ = self.running.wait();
        let _ = fs::remove_file(&self.data);
    }
}

/// Milliseconds since 1970.
fn now() -> i64 {
    let since = std::time::UNIX_EPOCH.elapsed().unwrap();
    since.as_millis() as i64
}

/// Knows the same invented person as the stand-in in the browser, and one play of today.
fn stand_in(asked: &Arc<AtomicUsize>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let asked = asked.clone();
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let line = request(&mut stream);
            let path = line.split(['?', ' ']).nth(1).unwrap_or_default();
            let song = json!({ "id": "test-song", "name": "Invented Orbit" });
            let answer = match path {
                "/api/token" => {
                    json!({ "access_token": "x", "expires_in": 3600, "refresh_token": "later" })
                }
                "/v1/me" => json!({ "id": "invented-profile", "account_id": "acc1" }),
                "/v1/me/player/recently-played" => {
                    asked.fetch_add(1, Ordering::SeqCst);
                    json!({ "items": [{ "played_at": this_hour(), "track": song }] })
                }
                _ => json!({ "items": [] }),
            };
            let body = answer.to_string();
            let head = "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length:";
            let _ = write!(stream, "{head} {}\r\n\r\n{body}", body.len());
        }
    });
    address
}

/// Reads the whole request and hands out its first line.
fn request(stream: &mut TcpStream) -> String {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    let _ = reader.read_line(&mut first);
    let mut length = 0;
    let mut line = String::new();
    while reader.read_line(&mut line).is_ok_and(|read| read > 2) {
        if let Some(text) = line.to_lowercase().strip_prefix("content-length:") {
            length = text.trim().parse().unwrap();
        }
        line.clear();
    }
    let _ = reader.read_exact(&mut vec![0; length]);
    first
}

fn date(utc_ms: i64) -> analytify_core::Date {
    analytify_core::Moment::from_utc(utc_ms, 0).date
}

/// The beginning of this hour, as Spotify writes it.
pub fn this_hour() -> String {
    let now = now();
    let hour = now.rem_euclid(DAY) / HOUR;
    format!("{}T{hour:02}:00:00.000Z", date(now))
}

/// What the previous Analytify saved: a list of a week ago and one play of last month.
pub fn old_data() -> String {
    let today = now();
    let account = "invented-profile";
    let mut rows = vec![
        json!({ "row": "account", "account": account, "today": date(today).to_string() }),
        json!({ "row": "snapshot", "account": account, "list": "songs", "range": "short_term",
            "day": date(today - 7 * DAY).to_string(),
            "entries": [[1, "old-one"], [2, "old-two"], [3, "test-song"]] }),
        json!({ "row": "play", "account": account, "song": "old-one",
            "utc_ms": today - 30 * DAY, "offset": 0 }),
    ];
    let songs = [
        ("old-one", "Invented Harbour"),
        ("old-two", "Invented Tide"),
        ("test-song", "Invented Orbit"),
    ];
    rows.extend(songs.map(|(id, title)| {
        json!({ "row": "item", "item": { "kind": "song", "id": id, "title": title, "album": null,
            "seconds": 200, "explicit": false, "url": null, "isrc": null, "artists": [] } })
    }));
    rows.iter().map(|row| format!("{row}\n")).collect()
}
