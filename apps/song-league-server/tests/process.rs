//! Starts the finished program the way a server would. Everything is invented.

use analytify_members::Club;
use analytify_storage::{Change, Engine, FileEngine, contract::now as wait};
use serde_json::json;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::PathBuf,
    process::{Child, ChildStderr, Command, Output, Stdio},
    rc::Rc,
    sync::{Mutex, MutexGuard, PoisonError},
};

/// A program that starts inherits every open file for a moment, and with it the lock on the data of
/// another test. So only one test runs at a time.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// A file of its own that is gone after the test.
struct Data {
    path: PathBuf,
    _alone: MutexGuard<'static, ()>,
}

impl Data {
    fn new(name: &str) -> Self {
        // A test that failed has nothing to do with the next one.
        let alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        let name = format!("song-league-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&path);
        Self {
            path,
            _alone: alone,
        }
    }

    fn program(&self) -> Command {
        let mut program = Command::new(env!("CARGO_BIN_EXE_analytify-song-league-server"));
        program
            .env("SONG_LEAGUE_DATA", &self.path)
            .env("SONG_LEAGUE_ADDRESS", "https://league.example/")
            .env("SONG_LEAGUE_LISTEN", "127.0.0.1:0")
            .env("TZ", "Asia/Tokyo")
            .stderr(Stdio::piped());
        program
    }

    fn open(&self) -> FileEngine {
        FileEngine::open(&self.path).unwrap()
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Ends with the test, also after a failure.
struct Running(Child, String, BufReader<ChildStderr>);

impl Running {
    fn start(data: &Data) -> Self {
        let mut child = data.program().spawn().unwrap();
        let mut line = String::new();
        let mut words = BufReader::new(child.stderr.take().unwrap());
        words.read_line(&mut line).unwrap();
        let address = line.trim().rsplit(' ').next().unwrap().into();
        Self(child, address, words)
    }

    /// Stops it and returns what else it said.
    fn stop(mut self) -> String {
        self.0.kill().unwrap();
        let mut words = String::new();
        self.2.read_to_string(&mut words).unwrap();
        words
    }

    fn send(&self, line: &str, headers: &str, body: &str) -> String {
        let mut stream = TcpStream::connect(&self.1).unwrap();
        let length = body.len();
        write!(
            stream,
            "{line} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\
             Content-Type: application/json\r\n{headers}Content-Length: {length}\r\n\r\n{body}"
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn error(output: Output) -> String {
    assert!(!output.status.success());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn the_owner_gets_in_and_a_restart_forgets_nobody() {
    let data = Data::new("restart");
    let output = data.program().arg("link").output().unwrap();
    let link = String::from_utf8(output.stdout).unwrap();
    let secret = link.trim().strip_prefix("https://league.example/join#");
    let secret = secret.unwrap_or_else(|| panic!("{link}"));

    let server = Running::start(&data);
    let body = json!({ "invitation": secret, "name": "Mira" }).to_string();
    let answer = server.send("POST /api/v1/join", "", &body);
    let cookie = answer.split("set-cookie: ").nth(1).unwrap();
    let cookie = format!("Cookie: {}\r\n", cookie.split(';').next().unwrap());
    let answer = server.send("POST /api/v1/scrobbler-key", &cookie, "{}");
    let key = answer.split('"').nth(3).unwrap();
    // While it runs, nobody else may write into the file.
    let blocked = error(data.program().arg("link").output().unwrap());
    assert!(blocked.contains("can't be opened"), "{blocked}");

    let listen = json!({ "listen_type": "single", "payload": [{
        "listened_at": 1_777_788_000,
        "track_metadata": {
            "artist_name": "Mira Vale", "track_name": "Uferlicht",
            "additional_info": { "music_service_name": "Deezer" },
        },
    }]});
    let token = format!("Authorization: Token {key}\r\n");
    let answer = server.send("POST /1/submit-listens", &token, &listen.to_string());
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    drop(server);

    // The play belongs to the day on the clock where the server stands.
    let saved = wait(data.open().scan("scrobbler/".into())).unwrap();
    assert!(
        format!("{saved:?}").contains(r#"offset_minutes\":540"#),
        "{saved:?}"
    );
    let answer = Running::start(&data).send("GET /api/v1/me", &cookie, "");
    assert!(answer.contains(r#""name":"Mira""#), "{answer}");
}

#[test]
fn old_data_is_cleared_away_when_it_starts() {
    let data = Data::new("tidy");
    // A link from 1970.
    wait(Club::new(Rc::new(data.open())).first_link([1; 32], 0)).unwrap();
    let links = |data: &Data| {
        wait(data.open().keys("club/invitation/".into()))
            .unwrap()
            .len()
    };
    assert_eq!(links(&data), 1);
    let server = Running::start(&data);
    let wait_a_moment = |server: &Running| {
        for _ in 0..20 {
            server.send("GET /1/validate-token", "Authorization: Token x\r\n", "");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    wait_a_moment(&server);
    assert_eq!(server.stop(), "");
    assert_eq!(links(&data), 0);

    // Damage does not stop it, but whoever looks after it can see that.
    let broken = Change::Put("club/session/x".into(), "{}".into());
    wait(data.open().commit(vec![broken])).unwrap();
    let server = Running::start(&data);
    wait_a_moment(&server);
    assert!(server.stop().contains("could not be cleared away"));
}

#[test]
fn a_copy_is_only_good_if_everything_in_it_can_be_read() {
    let data = Data::new("check");
    assert!(
        data.program()
            .arg("link")
            .output()
            .unwrap()
            .status
            .success()
    );
    let copy = data.path.with_extension("copy");
    let check = || {
        let mut program = data.program();
        program.env("SONG_LEAGUE_DATA", "").arg("check").arg(&copy);
        program.output().unwrap()
    };
    std::fs::copy(&data.path, &copy).unwrap();
    let good = check();
    assert!(good.status.success(), "{good:?}");
    let words = String::from_utf8(good.stdout).unwrap();
    assert_eq!(words, "0 members with 0 plays can be read\n");
    for key in [
        "club/member/x",
        "league/pick/x",
        "league/points/x",
        "scrobbler/x/play/x",
    ] {
        std::fs::copy(&data.path, &copy).unwrap();
        let engine = FileEngine::open(&copy).unwrap();
        wait(engine.commit(vec![Change::Put(key.into(), "{}".into())])).unwrap();
        drop(engine);
        assert!(error(check()).contains("of no use"), "{key}");
    }
    // Cut off in its first line.
    std::fs::write(&copy, "{").unwrap();
    assert!(error(check()).contains("nothing in this copy"));
    std::fs::write(&copy, "").unwrap();
    assert!(error(check()).contains("nothing in this copy"));
    std::fs::remove_file(&copy).unwrap();
    assert!(error(check()).contains("nothing in this copy"));
    let nothing = data.program().arg("check").output().unwrap();
    assert!(error(nothing).contains("check <file>"));
}

#[test]
fn a_wrong_setting_is_named() {
    let data = Data::new("settings");
    let without = |name: &str, command: &[&str]| {
        let mut program = data.program();
        error(program.env(name, "").args(command).output().unwrap())
    };
    assert!(without("SONG_LEAGUE_DATA", &[]).contains("SONG_LEAGUE_DATA"));
    assert!(without("SONG_LEAGUE_ADDRESS", &["link"]).contains("SONG_LEAGUE_ADDRESS"));
    assert!(without("TZ", &["lnik"]).contains("lnik"));
    let mut program = data.program();
    let odd = program.env("SONG_LEAGUE_LISTEN", "nowhere").output();
    assert!(error(odd.unwrap()).contains("nowhere"));
}
