//! Starts the finished program the way a server would, next to a stand-in for Spotify. Everything
//! is invented.

mod common;

use analytify_storage::{Change, Engine, FileEngine, contract::now as wait};
use common::old_data;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Output, Stdio},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

/// A program that starts inherits every open file for a moment, and with it the lock on the data of
/// another test. So only one test runs at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn request(stream: &mut TcpStream) -> String {
    let mut text = String::new();
    let mut part = [0; 4096];
    loop {
        let length = stream.read(&mut part).unwrap_or(0);
        text += &String::from_utf8_lossy(&part[..length]);
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            assert!(length > 0, "it hung up");
            continue;
        };
        let head = head.to_lowercase();
        let expected = head.split("content-length: ").nth(1);
        let expected = expected.and_then(|rest| rest.lines().next()?.parse().ok());
        if body.len() >= expected.unwrap_or(0) || length == 0 {
            return text;
        }
    }
}

/// Knows one person with one play and one list.
fn spotify() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let asked = request(&mut stream);
            let song = json!({ "id": "a", "name": "Uferlicht" });
            let answer = if asked.starts_with("POST /api/token") {
                json!({ "access_token": "x", "expires_in": 3600, "refresh_token": "second" })
            } else if asked.starts_with("GET /v1/me ") {
                json!({ "id": "old-mira", "account_id": "id-mira" })
            } else if asked.starts_with("GET /v1/me/player") {
                json!({ "items": [{ "played_at": "2026-05-14T20:00:00.5Z", "track": song }] })
            } else if asked.starts_with("GET /v1/me/top/tracks") {
                json!({ "items": [song] })
            } else {
                json!({ "items": [] })
            };
            let body = answer.to_string();
            let length = body.len();
            let head = "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length:";
            let _ = write!(stream, "{head} {length}\r\n\r\n{body}");
        }
    });
    address
}

struct Data {
    path: PathBuf,
    spotify: String,
    _alone: MutexGuard<'static, ()>,
}

impl Data {
    fn new(name: &str) -> Self {
        // A test that failed has nothing to do with the next one.
        let alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let name = format!("analytify-server-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&path);
        Self {
            path,
            spotify: spotify(),
            _alone: alone,
        }
    }

    fn program(&self) -> Command {
        let mut program = Command::new(env!("CARGO_BIN_EXE_analytify-server"));
        program
            .env("ANALYTIFY_DATA", &self.path)
            .env("ANALYTIFY_LISTEN", "127.0.0.1:0")
            .env("ANALYTIFY_SPOTIFY", &self.spotify)
            .env("NO_PROXY", "127.0.0.1")
            .env("TZ", "Asia/Tokyo")
            .stderr(Stdio::piped());
        program
    }

    fn saved(&self) -> String {
        let engine = FileEngine::open(&self.path).unwrap();
        format!("{:?}", wait(engine.scan(String::new())).unwrap())
    }

    fn import(&self, text: &str) -> Output {
        let file = self.path.with_extension("jsonl");
        std::fs::write(&file, text).unwrap();
        let output = self.program().arg("import").arg(&file).output().unwrap();
        std::fs::remove_file(file).unwrap();
        output
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Ends with the test, also after a failure.
struct Running(Child, String);

impl Running {
    fn start(data: &Data) -> Self {
        Self::with(&mut data.program())
    }

    fn with(program: &mut Command) -> Self {
        let mut child = program.spawn().unwrap();
        let mut line = String::new();
        let mut words = BufReader::new(child.stderr.take().unwrap());
        words.read_line(&mut line).unwrap();
        // Whatever else it says must not fill the pipe.
        thread::spawn(move || std::io::copy(&mut words, &mut std::io::sink()));
        Self(child, line.trim().rsplit(' ').next().unwrap().into())
    }

    fn send(&self, line: &str, key: &str, body: &str) -> Value {
        let mut stream = TcpStream::connect(&self.1).unwrap();
        let length = body.len();
        write!(
            stream,
            "{line} HTTP/1.1\r\nHost: test\r\nConnection: close\r\nAuthorization: Bearer {key}\r\n\
             Content-Type: application/json\r\nContent-Length: {length}\r\n\r\n{body}"
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (_, body) = answer.split_once("\r\n\r\n").unwrap();
        serde_json::from_str(body).unwrap_or_else(|_| panic!("{answer}"))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn old_data_new_data_and_a_restart() {
    let data = Data::new("all");
    let output = data.import(&old_data(&["mira", "jon"]));
    let words = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(
        words.contains("6 plays") && words.contains("2 lists"),
        "{words}"
    );
    // Only counts, because this ends up in a log.
    assert!(
        !words.contains("mira") && !words.contains("Song"),
        "{words}"
    );

    let mut child = data.program();
    let child = child
        .args(["import", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child = child.spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(old_data(&["mira"]).as_bytes()).unwrap();
    drop(input);
    let words = child.wait_with_output().unwrap().stdout;
    let words = String::from_utf8(words).unwrap();
    assert!(
        words.contains("0 plays and 0 lists. Already there: 4"),
        "{words}"
    );

    let server = Running::start(&data);
    let body = json!({ "access": "x" }).to_string();
    let key = server.send("POST /api/v1/devices", "", &body);
    let key = key["key"].as_str().unwrap();
    let grant = json!({ "client": "c", "refresh": "first" }).to_string();
    server.send("PUT /api/v1/collecting", key, &grant);
    let status = || server.send("GET /api/v1/status", key, "");
    let collected = |_| {
        thread::sleep(Duration::from_millis(50));
        status()["collecting"]["last_ms"].is_i64()
    };
    assert!((0..100).any(collected), "{}", status());
    let marks = server.send("GET /api/v1/marks", key, "");
    let months = marks["marks"].as_object().unwrap().len();
    // While it runs, nobody else may write into the file.
    assert!(!data.import("").status.success());
    drop(server);

    let saved = data.saved();
    assert!(saved.contains("second") && !saved.contains("first"));
    // The play belongs to the day on the clock where the server stands.
    assert!(saved.contains("/2026-05-15/") || saved.contains(r#"offset_minutes\":540"#));
    assert!(saved.contains("waiting"), "Jon was not here yet");
    let server = Running::start(&data);
    let again = server.send("GET /api/v1/marks", key, "");
    assert_eq!(again["marks"].as_object().unwrap().len(), months);
}

/// Whoever looks after the server can see it in the log.
#[test]
fn damage_does_not_stop_it_but_is_reported() {
    let data = Data::new("damage");
    let words = |broken: &[&str]| {
        let engine = FileEngine::open(&data.path).unwrap();
        let put = |key: &&str| Change::Put((*key).into(), "{}".into());
        wait(engine.commit(broken.iter().map(put).collect())).unwrap();
        drop(engine);
        let mut child = data.program().spawn().unwrap();
        thread::sleep(Duration::from_millis(700));
        child.kill().unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stderr).unwrap()
    };
    assert_eq!(words(&[]).lines().count(), 1);
    let damaged = words(&["server/device/x", "server/account/x"]);
    assert!(
        damaged.contains("Old devices could not be cleared away"),
        "{damaged}"
    );
    assert!(
        damaged.contains("The data of the people could not be read"),
        "{damaged}"
    );
    // Everyone can read the log of an import, so it doesn't say whose record it was.
    let import = data.import(&old_data(&["mira"]));
    let log = String::from_utf8(import.stderr).unwrap();
    assert!(!import.status.success() && log.contains("stopped early"));
    assert!(!log.contains("server/"), "{log}");
}

#[test]
fn a_copy_is_only_good_if_everything_in_it_can_be_read() {
    let data = Data::new("check");
    assert!(data.import(&old_data(&["mira", "jon"])).status.success());
    let copy = data.path.with_extension("copy");
    let check = |file: &std::path::Path| {
        let mut program = data.program();
        program.env("ANALYTIFY_DATA", "").arg("check").arg(file);
        let output = program.output().unwrap();
        let words = [output.stdout, output.stderr].concat();
        (output.status.success(), String::from_utf8(words).unwrap())
    };

    // The daily copy is made while the server has the file open.
    let server = Running::start(&data);
    std::fs::copy(&data.path, &copy).unwrap();
    drop(server);
    let good = "2 accounts, 6 plays and 2 lists can be read\n";
    assert_eq!(check(&copy), (true, good.into()));

    // One letter is different.
    let mut bytes = std::fs::read(&copy).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    std::fs::write(&copy, bytes).unwrap();
    let (fine, words) = check(&copy);
    assert!(!fine && words.contains("it is damaged"), "{words}");

    // Every line is whole, but a person or a device can't be read.
    for key in ["server/account/x", "server/device/x"] {
        std::fs::copy(&data.path, &copy).unwrap();
        let engine = FileEngine::open(&copy).unwrap();
        wait(engine.commit(vec![Change::Put(key.into(), "{}".into())])).unwrap();
        drop(engine);
        let (fine, words) = check(&copy);
        assert!(!fine && words.contains("of no use"), "{words}");
        // This ends up in a log.
        assert!(!words.contains("server/"), "{words}");
    }

    // Cut off in its first line.
    std::fs::write(&copy, "{").unwrap();
    assert!(check(&copy).1.contains("nothing in this copy"));
    std::fs::write(&copy, "").unwrap();
    assert!(check(&copy).1.contains("nothing in this copy"));
    std::fs::remove_file(&copy).unwrap();
    assert!(!check(&copy).0);
    assert!(!copy.exists(), "a check makes no file");
}

#[test]
fn friends_are_only_there_if_the_setting_says_so() {
    let data = Data::new("friends");
    for (value, error) in [("", "switched-off"), ("on", "signed-out")] {
        let server = Running::with(data.program().env("ANALYTIFY_FRIENDS", value));
        let answer = server.send("GET /api/v1/friends", "nobody", "");
        assert_eq!(answer["error"], error);
    }
}

#[test]
fn a_wrong_setting_is_named() {
    let data = Data::new("settings");
    let without = |name: &str, value: &str, command: &[&str]| {
        let mut program = data.program();
        let output = program.env(name, value).args(command).output().unwrap();
        assert!(!output.status.success());
        String::from_utf8(output.stderr).unwrap()
    };
    assert!(without("ANALYTIFY_DATA", "", &[]).contains("ANALYTIFY_DATA"));
    assert!(without("ANALYTIFY_DATA", "/", &[]).contains("the disk refuses"));
    assert!(without("ANALYTIFY_FRIENDS", "yes", &[]).contains("ANALYTIFY_FRIENDS"));
    assert!(without("ANALYTIFY_LISTEN", "nowhere", &[]).contains("nowhere"));
    // Keys of real people never go to another address.
    let far = without("ANALYTIFY_SPOTIFY", "http://elsewhere.example", &[]);
    assert!(far.contains("ANALYTIFY_SPOTIFY"));
    assert!(without("TZ", "", &["unknown"]).contains("unknown"));
    assert!(without("TZ", "", &["import"]).contains("import <file>"));
    assert!(without("TZ", "", &["check"]).contains("check <file>"));
    assert!(without("TZ", "", &["import", "/nothing/here"]).contains("/nothing/here"));
    let broken = data.import("{}");
    assert!(
        String::from_utf8(broken.stderr)
            .unwrap()
            .contains("Nothing was imported")
    );
}
