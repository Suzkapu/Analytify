use super::*;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

pub const KEEPS_SESSION: bool = false;

/// Registered at Spotify. Spotify accepts any other port as well if this one is taken.
const PORT: u16 = 43821;
const PATIENCE: Duration = Duration::from_secs(15 * 60);

const DONE: &str = "<!doctype html><meta charset=utf-8><title>Analytify</title>\
<body style='background:#1c1c1c;color:#fff;font:1.25rem system-ui;display:grid;place-content:center;height:90vh;text-align:center'>\
<p>Du kannst zu Analytify zurückkehren.<p>You can return to Analytify.";

pub fn folder() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join("analytify"))
}

pub async fn copy_text(text: &str) -> bool {
    // On Linux the text is gone from the clipboard once this object is dropped.
    static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
    let Ok(mut clipboard) = CLIPBOARD.lock() else {
        return false;
    };
    if clipboard.is_none() {
        *clipboard = arboard::Clipboard::new().ok();
    }
    clipboard
        .as_mut()
        .is_some_and(|clipboard| clipboard.set_text(text).is_ok())
}

pub async fn share_link(_title: &str, url: &str) -> Handover {
    if copy_text(url).await {
        Handover::Copied
    } else {
        Handover::Failed
    }
}

/// Puts a file into the downloads and never over another one.
pub fn save_file(name: &str, text: &str) -> FileSaved {
    let saved = dirs::download_dir()
        .or_else(dirs::home_dir)
        .and_then(|folder| write_new(&folder, name, text).ok());
    saved.map_or(FileSaved::Failed, FileSaved::Downloads)
}

/// Returns the name that was still free, such as `plays (2).json`.
fn write_new(folder: &std::path::Path, name: &str, text: &str) -> std::io::Result<String> {
    let (stem, ending) = name.rsplit_once('.').unwrap_or((name, ""));
    let mut number = 1;
    loop {
        let name = match number {
            1 => name.to_string(),
            _ => format!("{stem} ({number}).{ending}"),
        };
        let path = folder.join(&name);
        match std::fs::File::create_new(&path) {
            Ok(mut file) => {
                let written = std::io::Write::write_all(&mut file, text.as_bytes())
                    .and_then(|()| file.sync_all());
                if written.is_err() {
                    // Half an export looks like a whole one.
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                }
                return written.map(|()| name);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(error),
        }
    }
}

/// A computer has no home screen for it.
pub fn can_add_widget() -> bool {
    false
}
pub fn add_widget() -> bool {
    false
}
pub fn redraw_widget() {}

pub fn path_and_query() -> (String, String) {
    ("/".into(), String::new())
}

/// Only Android has a back button that can lead out of the app.
pub fn leave_app() {}

/// Waits on this computer for the browser to come back from another website.
pub struct WayBack {
    listener: TcpListener,
    path: &'static str,
}

impl WayBack {
    /// Only on Android the app can start again before the browser is done.
    pub async fn resume(_: &str, _: &str) -> Option<String> {
        None
    }

    /// The address to register at the other website.
    pub fn registered(path: &str) -> String {
        format!("http://127.0.0.1:{PORT}{path}")
    }

    pub async fn prepare(path: &'static str) -> Option<Self> {
        let listener = match TcpListener::bind(("127.0.0.1", PORT)).await {
            Ok(listener) => listener,
            Err(_) => TcpListener::bind(("127.0.0.1", 0)).await.ok()?,
        };
        Some(Self { listener, path })
    }

    pub fn address(&self) -> String {
        let port = self.listener.local_addr().map_or(PORT, |a| a.port());
        format!("http://127.0.0.1:{port}{}", self.path)
    }

    /// Opens the browser and returns the query it comes back with. Requests without `proof`
    /// come from somewhere else and are turned away.
    pub async fn visit(self, url: &str, proof: &str) -> Option<String> {
        webbrowser::open(url).ok()?;
        self.answer(proof).await
    }

    async fn answer(self, proof: &str) -> Option<String> {
        let wait = async {
            loop {
                let Ok((mut stream, _)) = self.listener.accept().await else {
                    continue;
                };
                let request = tokio::time::timeout(Duration::from_secs(5), first_line(&mut stream));
                let query = request
                    .await
                    .ok()
                    .flatten()
                    .and_then(|line| query_of(&line, self.path, proof));
                let (status, page) = match query {
                    Some(_) => ("200 OK", DONE),
                    None => ("404 Not Found", ""),
                };
                let _ = stream.write_all(format!("HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}", page.len()).as_bytes()).await;
                let _ = stream.shutdown().await;
                if query.is_some() {
                    return query;
                }
            }
        };
        tokio::time::timeout(PATIENCE, wait).await.ok().flatten()
    }
}

async fn first_line(stream: &mut TcpStream) -> Option<String> {
    let mut reader = BufReader::new(tokio::io::AsyncReadExt::take(stream, 8192));
    let mut line = String::new();
    reader.read_line(&mut line).await.ok()?;
    let first = line.clone();
    // Read the headers too, otherwise the browser reports a broken connection.
    while !line.trim().is_empty() {
        line.clear();
        reader.read_line(&mut line).await.ok()?;
    }
    Some(first)
}

fn query_of(request: &str, path: &str, proof: &str) -> Option<String> {
    let address = request.strip_prefix("GET ")?.split(' ').next()?;
    let (asked, query) = address.split_once('?')?;
    let belongs = asked == path && query.split('&').any(|part| part == proof);
    belongs.then(|| query.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_expected_return_counts() {
        let query = |line| query_of(line, "/callback", "state=abc");
        assert_eq!(
            query("GET /callback?code=1&state=abc HTTP/1.1").as_deref(),
            Some("code=1&state=abc")
        );
        assert_eq!(query("GET /callback?code=1&state=abcd HTTP/1.1"), None);
        assert_eq!(query("GET /favicon.ico HTTP/1.1"), None);
        assert_eq!(query("POST /callback?code=1&state=abc HTTP/1.1"), None);
    }

    #[tokio::test]
    async fn waits_until_the_right_answer_arrives() {
        let way = WayBack::prepare("/callback").await.unwrap();
        let port = way.listener.local_addr().unwrap().port();
        let ask = |path: &'static str| async move {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
            let request = format!("GET {path} HTTP/1.1\r\nHost: x\r\n\r\n");
            stream.write_all(request.as_bytes()).await.unwrap();
            let mut text = String::new();
            tokio::io::AsyncReadExt::read_to_string(&mut stream, &mut text)
                .await
                .unwrap();
            text
        };
        let visits = async {
            assert!(ask("/callback?code=x&state=forged").await.contains("404"));
            assert!(ask("/callback?code=1&state=abc").await.contains("200 OK"));
        };
        let (answer, ()) = tokio::join!(way.answer("state=abc"), visits);
        assert_eq!(answer.as_deref(), Some("code=1&state=abc"));
    }

    #[test]
    fn a_file_never_replaces_another_one() {
        let folder = std::env::temp_dir().join(format!("analytify-files-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let names = ["1", "2", "3"].map(|text| write_new(&folder, "music.json", text).unwrap());
        assert_eq!(names, ["music.json", "music (2).json", "music (3).json"]);
        for (name, text) in names.iter().zip(["1", "2", "3"]) {
            assert_eq!(std::fs::read_to_string(folder.join(name)).unwrap(), text);
        }
        assert!(write_new(&folder.join("missing"), "music.json", "").is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
