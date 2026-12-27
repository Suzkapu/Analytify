use analytify_core::SourceError;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{task::Poll, time::Duration};

/// Spotify recommends three to five.
const RETRIES: u32 = 3;
/// How long an answer may take.
pub const PATIENCE: Duration = Duration::from_secs(20);
/// Nobody looks at an empty page for longer than this.
const LONGEST_BREAK: Duration = Duration::from_secs(10);

/// Why there is no answer, and how many seconds Spotify wants to be left alone.
#[derive(Debug)]
pub struct Refusal {
    error: SourceError,
    seconds: Option<u64>,
}

impl From<SourceError> for Refusal {
    fn from(error: SourceError) -> Self {
        let seconds = None;
        Self { error, seconds }
    }
}

impl From<Refusal> for SourceError {
    fn from(refusal: Refusal) -> Self {
        refusal.error
    }
}

/// How long to wait before asking again, if that makes sense at all. A list with many pages easily
/// reaches the limit for a moment, and one refused page would lose all the others.
fn break_after(refusal: &Refusal, retries: u32, online: bool) -> Option<Duration> {
    match refusal.error {
        SourceError::Busy if retries < RETRIES => {}
        // Without any connection there is nothing to wait for.
        SourceError::Offline if !online => return None,
        // One lost answer or a short hiccup at Spotify. A real problem is still there after it.
        SourceError::Offline | SourceError::Failed if retries == 0 => {
            return Some(Duration::from_secs(1));
        }
        _ => return None,
    }
    // A browser may keep the wish of the server to itself.
    let wait = Duration::from_secs(refusal.seconds.unwrap_or(1 << retries));
    (wait <= LONGEST_BREAK).then_some(wait)
}

/// Ends the wait for an answer that never comes. The apps leave that to their own library.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
async fn in_time<T>(
    answer: impl Future<Output = Result<T, Refusal>>,
    limit: impl Future<Output = ()>,
) -> Result<T, Refusal> {
    let (mut answer, mut limit) = (std::pin::pin!(answer), std::pin::pin!(limit));
    std::future::poll_fn(|context| match answer.as_mut().poll(context) {
        // An answer counts even if someone only looks at it after the time is up.
        Poll::Pending => {
            let over = limit.as_mut().poll(context);
            over.map(|()| Err(SourceError::Offline.into()))
        }
        answer => answer,
    })
    .await
}

/// Asks again after a short break if Spotify wants one or the answer got lost. Only for reading, because writing twice
/// could add something twice.
async fn patiently<T>(ask: impl AsyncFnMut() -> Result<T, Refusal>) -> Result<T, SourceError> {
    let pause = analytify_platform::pause;
    patiently_with(ask, pause, analytify_platform::is_online).await
}

pub async fn patiently_with<T, P: Future<Output = ()>>(
    mut ask: impl AsyncFnMut() -> Result<T, Refusal>,
    pause: impl Fn(Duration) -> P,
    is_online: impl Fn() -> bool,
) -> Result<T, SourceError> {
    let mut retries = 0;
    loop {
        let refusal = match ask().await {
            Ok(answer) => return Ok(answer),
            Err(refusal) => refusal,
        };
        let online = is_online();
        let Some(wait) = break_after(&refusal, retries, online) else {
            return Err(refusal.error);
        };
        pause(wait).await;
        retries += 1;
    }
}

/// Turns a refusal into something a screen can explain.
pub fn error_for(status: u16, body: &str) -> SourceError {
    match status {
        400 | 401 => SourceError::Reconnect,
        403 | 404 => SourceError::Denied,
        429 if reason(body).as_deref() == Some("QUOTA_EXCEEDED") => SourceError::UsedUp,
        429 => SourceError::Busy,
        _ => SourceError::Failed,
    }
}

/// Why Spotify refused, if it says so.
fn reason(body: &str) -> Option<String> {
    let body: Value = serde_json::from_str(body).ok()?;
    Some(body["error"]["reason"].as_str()?.to_string())
}

/// Like `error_for`, but only the token address answers 400 to an expired sign-in.
pub fn api_error_for(status: u16, body: &str) -> SourceError {
    match status {
        400 => SourceError::Denied,
        status => error_for(status, body),
    }
}

/// An answer that arrived but does not fit says nothing about the connection.
fn understood<T: DeserializeOwned>(body: &str) -> Result<T, SourceError> {
    serde_json::from_str(body).map_err(|_| SourceError::Unreadable)
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use gloo_net::http::{Request, Response};

    async fn read<T: DeserializeOwned>(
        response: impl Future<Output = Result<Response, gloo_net::Error>>,
        error_for: fn(u16, &str) -> SourceError,
    ) -> Result<T, Refusal> {
        let limit = analytify_platform::pause(PATIENCE);
        in_time(read_all(response, error_for), limit).await
    }

    async fn read_all<T: DeserializeOwned>(
        response: impl Future<Output = Result<Response, gloo_net::Error>>,
        error_for: fn(u16, &str) -> SourceError,
    ) -> Result<T, Refusal> {
        let response = response.await;
        let response = response.map_err(|_| SourceError::Offline)?;
        let body = response.text().await.map_err(|_| SourceError::Offline)?;
        if !response.ok() {
            let error = error_for(response.status(), &body);
            let seconds = response.headers().get("Retry-After");
            let seconds = seconds.and_then(|text| text.parse().ok());
            return Err(Refusal { error, seconds });
        }
        Ok(understood(&body)?)
    }

    pub async fn get<T: DeserializeOwned>(url: &str, token: &str) -> Result<T, SourceError> {
        patiently(async || {
            let request = Request::get(url).header("Authorization", &format!("Bearer {token}"));
            read(request.send(), api_error_for).await
        })
        .await
    }

    pub async fn post_json<T: DeserializeOwned>(
        url: &str,
        token: &str,
        body: &Value,
    ) -> Result<T, SourceError> {
        let request = Request::post(url)
            .header("Authorization", &format!("Bearer {token}"))
            .json(body)
            .map_err(|_| SourceError::Offline)?;
        Ok(read(request.send(), api_error_for).await?)
    }

    pub async fn post_form<T: DeserializeOwned>(url: &str, body: String) -> Result<T, SourceError> {
        let request = Request::post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .map_err(|_| SourceError::Offline)?;
        Ok(read(request.send(), error_for).await?)
    }
}
#[cfg(target_arch = "wasm32")]
pub use web::{get, post_form, post_json};

/// Requests outside a browser.
#[cfg(not(target_arch = "wasm32"))]
pub mod wire {
    use super::*;
    use reqwest::RequestBuilder;

    pub async fn read<T: DeserializeOwned>(
        request: RequestBuilder,
        error_for: fn(u16, &str) -> SourceError,
    ) -> Result<T, Refusal> {
        let response = request.send().await.map_err(|_| SourceError::Offline)?;
        let status = response.status();
        let seconds = response.headers().get("Retry-After");
        let seconds = seconds.and_then(|text| text.to_str().ok()?.parse().ok());
        let body = response.text().await.map_err(|_| SourceError::Offline)?;
        if !status.is_success() {
            let error = error_for(status.as_u16(), &body);
            return Err(Refusal { error, seconds });
        }
        Ok(understood(&body)?)
    }
}

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native {
    use super::{wire::read, *};
    use reqwest::Client;
    use std::sync::OnceLock;

    fn client() -> &'static Client {
        static CLIENT: OnceLock<Client> = OnceLock::new();
        CLIENT.get_or_init(|| {
            Client::builder()
                // The tests talk to a server on the same computer.
                .https_only(!cfg!(test))
                .timeout(PATIENCE)
                .build()
                .expect("the certificates are part of the app")
        })
    }

    pub async fn get<T: DeserializeOwned>(url: &str, token: &str) -> Result<T, SourceError> {
        patiently(async || read(client().get(url).bearer_auth(token), api_error_for).await).await
    }

    pub async fn post_json<T: DeserializeOwned>(
        url: &str,
        token: &str,
        body: &Value,
    ) -> Result<T, SourceError> {
        let request = client().post(url).bearer_auth(token);
        let request = request.header("Content-Type", "application/json");
        Ok(read(request.body(body.to_string()), api_error_for).await?)
    }

    pub async fn post_form<T: DeserializeOwned>(url: &str, body: String) -> Result<T, SourceError> {
        let kind = "application/x-www-form-urlencoded";
        let request = client().post(url).header("Content-Type", kind);
        Ok(read(request.body(body), error_for).await?)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use serde_json::json;
        use std::{
            io::{Read, Write},
            net::TcpListener,
            thread::{self, JoinHandle},
        };

        /// Answers one request and returns its text in lower case.
        fn server(answer: &'static str) -> (String, JoinHandle<String>) {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = format!("http://{}/songs", listener.local_addr().unwrap());
            let heard = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut text = String::new();
                let mut part = [0; 1024];
                // The body has arrived once it is as long as announced.
                while !complete(&text) {
                    let length = stream.read(&mut part).unwrap();
                    text += &String::from_utf8_lossy(&part[..length]).to_lowercase();
                }
                stream.write_all(answer.as_bytes()).unwrap();
                text
            });
            (address, heard)
        }

        fn complete(request: &str) -> bool {
            let Some((head, body)) = request.split_once("\r\n\r\n") else {
                return false;
            };
            let length = head.split("content-length: ").nth(1);
            let length = length.and_then(|rest| rest.lines().next()?.parse().ok());
            body.len() >= length.unwrap_or(0)
        }

        fn wait<T>(work: impl Future<Output = T>) -> T {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(work)
        }

        const GOOD: &str = "HTTP/1.1 201 Created\r\nContent-Length: 10\r\n\r\n{\"id\":\"x\"}";
        const REFUSED: &str = "HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n";

        #[test]
        fn reading_carries_the_token() {
            let (url, heard) = server(GOOD);
            assert_eq!(wait(get(&url, "secret")), Ok(json!({"id": "x"})));
            let heard = heard.join().unwrap();
            assert!(heard.starts_with("get /songs "), "{heard}");
            assert!(heard.contains("authorization: bearer secret\r\n"));

            let (url, _) = server(REFUSED);
            let answer = wait(get::<Value>(&url, "secret"));
            assert_eq!(answer, Err(SourceError::Denied));
        }

        #[test]
        fn reading_goes_on_after_a_short_break_and_writing_does_not() {
            const BUSY: &str = "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 0\r\nConnection: close\r\nContent-Length: 0\r\n\r\n";
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/songs", listener.local_addr().unwrap());
            thread::spawn(move || {
                for answer in [BUSY, GOOD, BUSY] {
                    let (mut stream, _) = listener.accept().unwrap();
                    let _ = stream.read(&mut [0; 1024]).unwrap();
                    stream.write_all(answer.as_bytes()).unwrap();
                }
            });
            assert_eq!(wait(get(&url, "secret")), Ok(json!({"id": "x"})));
            let answer = wait(post_json::<Value>(&url, "secret", &json!({})));
            assert_eq!(answer, Err(SourceError::Busy));
        }

        #[test]
        fn reading_survives_one_lost_answer_and_writing_is_never_repeated() {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/songs", listener.local_addr().unwrap());
            let asked = thread::spawn(move || {
                for answer in ["", GOOD, ""] {
                    let (mut stream, _) = listener.accept().unwrap();
                    let _ = stream.read(&mut [0; 1024]).unwrap();
                    stream.write_all(answer.as_bytes()).unwrap();
                }
                listener.set_nonblocking(true).unwrap();
                thread::sleep(Duration::from_millis(1500));
                listener.accept().is_err()
            });
            assert_eq!(wait(get(&url, "secret")), Ok(json!({"id": "x"})));
            let answer = wait(post_json::<Value>(&url, "secret", &json!({})));
            assert_eq!(answer, Err(SourceError::Offline));
            assert!(asked.join().unwrap(), "wrote twice");
        }

        #[test]
        fn a_strange_answer_is_not_a_lost_connection() {
            const STRANGE: &str = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
            const CUT: &str = "HTTP/1.1 200 OK\r\nContent-Length: 20\r\n\r\n[1";
            for (answer, error) in [
                (STRANGE, SourceError::Unreadable),
                (CUT, SourceError::Offline),
            ] {
                let (url, _) = server(answer);
                assert_eq!(wait(get::<Vec<u8>>(&url, "secret")), Err(error));
            }
        }

        #[test]
        fn writing_carries_the_token_and_the_content() {
            let (url, heard) = server(GOOD);
            let answer = wait(post_json(&url, "secret", &json!({"name": "mix"})));
            assert_eq!(answer, Ok(json!({"id": "x"})));
            let heard = heard.join().unwrap();
            assert!(heard.starts_with("post /songs "), "{heard}");
            assert!(heard.contains("authorization: bearer secret\r\n"));
            assert!(heard.contains("content-type: application/json\r\n"));
            assert!(heard.ends_with(r#"{"name":"mix"}"#), "{heard}");

            let (url, _) = server(REFUSED);
            let answer = wait(post_json::<Value>(&url, "secret", &json!({})));
            assert_eq!(answer, Err(SourceError::Denied));
        }

        #[test]
        fn a_form_has_no_token_and_a_refusal_asks_to_sign_in_again() {
            let (url, heard) = server(GOOD);
            assert_eq!(
                wait(post_form(&url, "a=1&b=2".into())),
                Ok(json!({"id": "x"}))
            );
            let heard = heard.join().unwrap();
            assert!(heard.starts_with("post /songs "), "{heard}");
            assert!(!heard.contains("authorization"));
            assert!(heard.contains("content-type: application/x-www-form-urlencoded\r\n"));
            assert!(heard.ends_with("\r\n\r\na=1&b=2"), "{heard}");

            let (url, _) = server(REFUSED);
            let answer = wait(post_form::<Value>(&url, String::new()));
            assert_eq!(answer, Err(SourceError::Reconnect));
        }
    }
}
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use native::{get, post_form, post_json};

/// Without a device a test says what Spotify answers.
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
mod headless {
    use super::*;
    use analytify_platform::pretend::{Request, ask};

    async fn read<T: DeserializeOwned>(
        way: &'static str,
        (url, token): (&str, Option<&str>),
        body: String,
        error_for: fn(u16, &str) -> SourceError,
    ) -> Result<T, Refusal> {
        let (url, key) = (url.into(), token.map(str::to_string));
        let answer = ask(Request {
            way,
            url,
            key,
            body,
        })
        .await;
        let (status, body) = answer.ok_or(SourceError::Offline)?;
        if !(200..=299).contains(&status) {
            return Err(error_for(status, &body).into());
        }
        Ok(understood(&body)?)
    }

    pub async fn get<T: DeserializeOwned>(url: &str, token: &str) -> Result<T, SourceError> {
        patiently(async || read("GET", (url, Some(token)), String::new(), api_error_for).await)
            .await
    }

    pub async fn post_json<T: DeserializeOwned>(
        url: &str,
        token: &str,
        body: &Value,
    ) -> Result<T, SourceError> {
        let to = (url, Some(token));
        Ok(read("POST", to, body.to_string(), api_error_for).await?)
    }

    pub async fn post_form<T: DeserializeOwned>(url: &str, body: String) -> Result<T, SourceError> {
        Ok(read("POST", (url, None), body, error_for).await?)
    }
}
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
pub use headless::{get, post_form, post_json};

/// Percent-encodes a value for a query or a form.
pub fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn form(fields: &[(&str, &str)]) -> String {
    let pairs: Vec<_> = fields
        .iter()
        .map(|(key, value)| format!("{key}={}", encode(value)))
        .collect();
    pairs.join("&")
}

/// Reads one value from `?a=1&b=2`. The values we look for never contain escapes.
pub fn query_value<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_forms_and_reads_queries() {
        assert_eq!(
            form(&[("scope", "a b"), ("redirect_uri", "https://x.y/z")]),
            "scope=a%20b&redirect_uri=https%3A%2F%2Fx.y%2Fz"
        );
        assert_eq!(query_value("?code=1&state=abc", "state"), Some("abc"));
        assert_eq!(query_value("?error=access_denied", "code"), None);
    }

    #[test]
    fn an_answer_is_understood_or_called_unreadable() {
        assert_eq!(understood("[1, 2]"), Ok(vec![1, 2]));
        for strange in ["", "{}", "<html>"] {
            let answer = understood::<Vec<u8>>(strange);
            assert_eq!(answer, Err(SourceError::Unreadable), "{strange}");
        }
    }

    #[test]
    fn a_short_break_is_kept_and_a_long_one_is_reported() {
        let wait = |error, seconds, retries| {
            let wait = break_after(&Refusal { error, seconds }, retries, true);
            wait.map(|wait| wait.as_secs())
        };
        assert_eq!(wait(SourceError::Busy, Some(2), 0), Some(2));
        assert_eq!(wait(SourceError::Busy, Some(3600), 0), None);
        // Without a wish each break is longer than the one before, and the last try is the end.
        let breaks = [0, 1, 2, 3].map(|retries| wait(SourceError::Busy, None, retries));
        assert_eq!(breaks, [Some(1), Some(2), Some(4), None]);
        assert_eq!(wait(SourceError::UsedUp, Some(1), 0), None);
        // A single hiccup is not worth an error, a second one is.
        for error in [SourceError::Failed, SourceError::Offline] {
            let breaks = [0, 1].map(|retries| wait(error, None, retries));
            assert_eq!(breaks, [Some(1), None], "{error:?}");
        }
        for error in [SourceError::Denied, SourceError::Reconnect] {
            assert_eq!(wait(error, None, 0), None, "{error:?}");
        }
    }

    #[test]
    fn a_device_without_a_connection_says_so_at_once() {
        let again = |error: SourceError| break_after(&error.into(), 0, false).is_some();
        assert!(!again(SourceError::Offline));
        // These came from Spotify, so there was a connection.
        assert!(again(SourceError::Failed) && again(SourceError::Busy));
    }

    /// What every test of a whole page relies on.
    #[cfg(not(feature = "native"))]
    #[test]
    fn a_test_can_answer_in_place_of_spotify() {
        use analytify_platform::pretend::{Request, answer_with};
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let hears = |status: u16, text: &'static str| {
            let heard = heard.clone();
            answer_with(move |request| {
                heard.borrow_mut().push(request.clone());
                Some((status, text.into()))
            });
        };
        let body = serde_json::json!({"name": "mix"});
        hears(201, "[1]");
        assert_eq!(now(get("there", "secret")), Ok(vec![1]));
        assert_eq!(now(post_json("there", "secret", &body)), Ok(vec![1]));
        assert_eq!(now(post_form("there", "a=1".into())), Ok(vec![1]));
        let asked = |way, key: Option<&str>, body: &str| Request {
            way,
            url: "there".into(),
            key: key.map(str::to_string),
            body: body.into(),
        };
        let secret = Some("secret");
        let expected = [
            asked("GET", secret, ""),
            asked("POST", secret, r#"{"name":"mix"}"#),
            asked("POST", None, "a=1"),
        ];
        assert_eq!(heard.take(), expected);
        // Reading is tried again, writing never.
        hears(500, "");
        let failed = Err::<Vec<u8>, _>(SourceError::Failed);
        assert_eq!(now(get("there", "secret")), failed);
        assert_eq!(heard.take().len(), 2);
        assert_eq!(now(post_form("there", String::new())), failed);
        assert_eq!(heard.take().len(), 1);
        hears(400, "");
        assert_eq!(
            now(get("there", "secret")),
            Err::<Vec<u8>, _>(SourceError::Denied)
        );
        let over = now(post_form::<Vec<u8>>("there", String::new()));
        assert_eq!(over, Err(SourceError::Reconnect));
    }

    #[cfg(not(feature = "native"))]
    fn now<T>(work: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(work).poll(&mut context) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("nothing in here waits"),
        }
    }

    /// Without a device nothing really waits. The apps do, see their own test.
    #[cfg(not(feature = "native"))]
    #[test]
    fn asking_again_ends_after_three_times() {
        use std::task::{Context, Poll, Waker};
        let asked = std::cell::Cell::new(0);
        let mut work = std::pin::pin!(patiently(async || {
            asked.set(asked.get() + 1);
            // Without an end this would go on forever.
            assert!(asked.get() <= 4, "asked too often");
            Err::<(), _>(Refusal::from(SourceError::Busy))
        }));
        let answer = work.as_mut().poll(&mut Context::from_waker(Waker::noop()));
        assert_eq!(answer, Poll::Ready(Err(SourceError::Busy)));
        assert_eq!(asked.get(), 4);
    }

    /// What someone sees who looks once.
    fn look(
        answer: impl Future<Output = Result<u8, Refusal>>,
        limit: impl Future<Output = ()>,
    ) -> Poll<Result<u8, SourceError>> {
        let work = std::pin::pin!(in_time(answer, limit));
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        work.poll(&mut context).map_err(|refusal| refusal.error)
    }

    #[test]
    fn an_answer_that_never_comes_ends_with_the_time() {
        use std::future::{pending, ready};
        assert_eq!(look(pending(), pending()), Poll::Pending);
        let answer = look(pending(), ready(()));
        assert_eq!(answer, Poll::Ready(Err(SourceError::Offline)));
        // Someone who comes back late still gets what arrived meanwhile.
        assert_eq!(look(ready(Ok(1)), ready(())), Poll::Ready(Ok(1)));
    }

    #[test]
    fn status_codes_lead_to_the_right_next_step() {
        assert_eq!(error_for(401, ""), SourceError::Reconnect);
        assert_eq!(error_for(403, ""), SourceError::Denied);
        // Checking the connection would not help here.
        assert_eq!(error_for(502, "<html>"), SourceError::Failed);
        assert_eq!(error_for(400, ""), SourceError::Reconnect);
        assert_eq!(api_error_for(400, ""), SourceError::Denied);
        assert_eq!(api_error_for(401, ""), SourceError::Reconnect);
    }

    #[test]
    fn a_used_up_quota_is_not_a_short_wait() {
        let busy = r#"{"error": {"status": 429, "message": "Too many requests"}}"#;
        let used_up = r#"{"error": {"status": 429, "reason": "QUOTA_EXCEEDED"}}"#;
        for (body, error) in [
            ("", SourceError::Busy),
            (busy, SourceError::Busy),
            (used_up, SourceError::UsedUp),
        ] {
            assert_eq!(error_for(429, body), error, "{body}");
            assert_eq!(api_error_for(429, body), error, "{body}");
        }
    }
}
