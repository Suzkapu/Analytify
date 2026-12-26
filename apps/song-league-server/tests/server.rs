//! Talks to a real server on this computer. Every person, song and secret is invented.

use analytify_song_league_server::{House, Office, serve};
use analytify_storage::MemoryEngine;
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    rc::Rc,
};

struct Answer {
    code: u16,
    head: String,
    body: String,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|_| panic!("no JSON: {}", self.body))
    }
    fn error(&self) -> (u16, String) {
        (self.code, self.json()["error"].as_str().unwrap().into())
    }
    /// The session as a browser would send it back.
    fn cookie(&self) -> String {
        let line = self.head.lines().find(|l| l.starts_with("set-cookie: "));
        let cookie = line.unwrap().trim_start_matches("set-cookie: ");
        cookie.split(';').next().unwrap().into()
    }
}

struct Server(SocketAddr, String);

impl Server {
    /// Starts one with a link for its owner.
    fn start() -> Self {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build();
        let runtime = runtime.unwrap();
        let office = Office::open(|| Ok(House::new(Rc::<MemoryEngine>::default()))).unwrap();
        let link = runtime.block_on(office.link()).unwrap().unwrap().text;
        let listener = runtime.block_on(tokio::net::TcpListener::bind("127.0.0.1:0"));
        let listener = listener.unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || runtime.block_on(serve(listener, office)));
        Self(address, link)
    }

    fn send(&self, line: &str, headers: &[&str], body: &str) -> Answer {
        let mut stream = TcpStream::connect(self.0).unwrap();
        let headers: String = headers.iter().map(|h| format!("{h}\r\n")).collect();
        let length = body.len();
        let head = format!("{line} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n{headers}");
        // An answer can come before the whole request was read.
        let _ = write!(stream, "{head}Content-Length: {length}\r\n\r\n{body}");
        let mut text = String::new();
        let _ = stream.read_to_string(&mut text);
        let (head, body) = text.split_once("\r\n\r\n").expect("an answer");
        Answer {
            code: head.split(' ').nth(1).unwrap().parse().unwrap(),
            head: head.replace("\r\n", "\n"),
            body: body.into(),
        }
    }

    /// What the app does in the browser.
    fn app(&self, line: &str, cookie: &str, body: Value) -> Answer {
        let cookie = format!("Cookie: other=1; {cookie}");
        let json = "Content-Type: application/json";
        self.send(line, &[&cookie, json], &body.to_string())
    }

    fn join(&self, link: &str, name: &str) -> Answer {
        let body = json!({ "invitation": link, "name": name });
        self.app("POST /api/v1/join", "", body)
    }

    fn owner(&self) -> String {
        self.join(&self.1, "Mira").cookie()
    }

    fn invite(&self, cookie: &str, member: Value) -> Answer {
        self.app(
            "POST /api/v1/invitations",
            cookie,
            json!({ "member": member }),
        )
    }

    fn friend(&self, owner: &str, name: &str) -> String {
        let link = self.invite(owner, json!(null)).json();
        let answer = self.join(link["invitation"].as_str().unwrap(), name);
        assert_eq!(answer.code, 200);
        answer.cookie()
    }

    fn me(&self, cookie: &str) -> Answer {
        self.app("GET /api/v1/me", cookie, json!(null))
    }

    fn key(&self, cookie: &str) -> String {
        let answer = self.app("POST /api/v1/scrobbler-key", cookie, json!({}));
        answer.json()["key"].as_str().unwrap().into()
    }

    fn scrobble(&self, key: &str, services: &[&str]) -> Answer {
        self.scrobble_late(key, services, 0)
    }

    /// Delivers what someone heard days ago.
    fn scrobble_late(&self, key: &str, services: &[&str], days: u64) -> Answer {
        let now = std::time::SystemTime::now();
        let now = now.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() - days * 86_400;
        let listens = services.iter().enumerate().map(|(index, service)| {
            json!({
                "listened_at": now - 600 * (index as u64 + 1),
                "track_metadata": {
                    "artist_name": "Mira Vale", "track_name": "Uferlicht",
                    "additional_info": { "music_service_name": service },
                },
            })
        });
        let listens: Vec<_> = listens.collect();
        let body = json!({ "listen_type": "import", "payload": listens }).to_string();
        let key = format!("Authorization: Token {key}");
        self.send("POST /1/submit-listens", &[&key], &body)
    }
}

#[test]
fn a_friend_joins_and_their_scrobbler_delivers() {
    let server = Server::start();
    let owner = server.owner();
    let link = server.invite(&owner, json!(null)).json();
    let link = link["invitation"].as_str().unwrap();
    let look = json!({ "invitation": link });
    let look = server.app("POST /api/v1/invitations/look", "", look);
    assert_eq!(look.json(), json!({ "from": "Mira", "renews": null }));
    let jon = server.join(link, "Jon").cookie();
    let me = server.me(&jon).json();
    let id = me["id"].as_str().unwrap();
    let expected = json!({
        "id": id, "name": "Jon", "owner": false, "scrobbler": false,
        "plays": 0, "last_play_ms": null,
    });
    assert_eq!(me, expected);

    let key = server.key(&jon);
    let token = format!("Authorization: token {key}");
    let valid = server.send("GET /1/validate-token", &[&token], "").json();
    assert_eq!(
        (&valid["valid"], &valid["user_name"]),
        (&json!(true), &json!("Jon"))
    );
    // Only what may count is kept. The rest is not even saved.
    let services = ["Deezer", "Spotify", "YouTube Music", "Radio"];
    let answer = server.scrobble(&key, &services);
    assert_eq!(
        (answer.code, answer.json()),
        (200, json!({ "status": "ok" }))
    );
    let me = server.me(&jon).json();
    assert_eq!((&me["plays"], &me["scrobbler"]), (&json!(2), &json!(true)));
    assert!(me["last_play_ms"].as_i64().unwrap() > 1_777_788_000_000);
    // Nobody else has them.
    assert_eq!(server.me(&owner).json()["plays"], json!(0));

    let gone = server.app("DELETE /api/v1/scrobbler-key", &jon, json!({}));
    assert_eq!(gone.code, 200);
    assert_eq!(server.scrobble(&key, &["Deezer"]).code, 401);
}

#[test]
fn a_session_cannot_be_read_or_sent_by_another_page() {
    let server = Server::start();
    let answer = server.join(&server.1, "Mira");
    let line = answer.head.lines().find(|l| l.starts_with("set-cookie"));
    let line = line.unwrap();
    assert!(line.starts_with("set-cookie: __Host-session="), "{line}");
    for part in [
        "Path=/",
        "Secure",
        "HttpOnly",
        "SameSite=Strict",
        "Max-Age=31536000",
    ] {
        assert!(line.contains(part), "{part}");
    }
    let session = answer.cookie();
    assert!(!answer.body.contains(session.split('=').nth(1).unwrap()));
    // Every visit makes it last longer in the browser, too.
    assert_eq!(server.me(&session).cookie(), session);
    // A form on another page can't send JSON.
    let cookie = format!("Cookie: {session}");
    for kind in ["X-Nothing: 1", "Content-Type: text/plain"] {
        let answer = server.send("POST /api/v1/sign-out", &[&cookie, kind], "{}");
        assert_eq!(answer.error(), (415, "not-json".into()));
    }
    assert_eq!(server.me(&session).code, 200);
    assert!(!answer.head.contains("access-control"));
    assert!(answer.head.contains("cache-control: no-store"));

    let out = server.app("POST /api/v1/sign-out", &session, json!({}));
    assert!(out.head.contains("__Host-session=; ") && out.head.contains("Max-Age=0"));
    assert_eq!(server.me(&session).error(), (401, "signed-out".into()));
}

#[test]
fn without_a_session_nothing_opens() {
    let server = Server::start();
    for line in [
        "GET /api/v1/me",
        "GET /api/v1/members",
        "POST /api/v1/invitations",
        "POST /api/v1/scrobbler-key",
        "DELETE /api/v1/scrobbler-key",
        "DELETE /api/v1/members/someone",
    ] {
        for cookie in ["", "__Host-session=made-up", "x__Host-session=y"] {
            let answer = server.app(line, cookie, json!({}));
            assert_eq!(answer.error(), (401, "signed-out".into()), "{line}");
        }
    }
    assert_eq!(server.send("GET /elsewhere", &[], "").code, 404);
}

#[test]
fn every_refusal_has_a_name_the_app_can_explain() {
    let server = Server::start();
    let owner = server.owner();
    let jon = server.friend(&owner, "Jon");
    let error = |answer: Answer| answer.error();
    assert_eq!(error(server.join(&server.1, "Kim")), (410, "used".into()));
    assert_eq!(
        error(server.join("made up", "Kim")),
        (404, "unknown".into())
    );
    let link = server.invite(&owner, json!(null)).json();
    let link = link["invitation"].as_str().unwrap();
    assert_eq!(error(server.join(link, " ")), (422, "bad-name".into()));
    assert_eq!(error(server.join(link, "JON")), (409, "name-taken".into()));
    assert_eq!(
        error(server.invite(&jon, json!(null))),
        (403, "not-allowed".into())
    );
    let odd = server.app("POST /api/v1/join", "", json!({ "invitation": 7 }));
    assert_eq!(odd.error(), (400, "unreadable".into()));
}

#[test]
fn a_new_link_replaces_a_lost_device() {
    let server = Server::start();
    let owner = server.owner();
    let lost = server.friend(&owner, "Jon");
    let id = server.me(&lost).json()["id"].clone();
    let link = server.invite(&owner, id.clone()).json();
    let fresh = server
        .join(link["invitation"].as_str().unwrap(), "")
        .cookie();
    assert_eq!(server.me(&fresh).json()["id"], id);
    assert_eq!(server.me(&lost).code, 401);
}

#[test]
fn members_see_names_and_can_leave() {
    let server = Server::start();
    let owner = server.owner();
    let jon = server.friend(&owner, "Jon");
    let kim = server.friend(&owner, "Kim");
    server.scrobble(&server.key(&jon), &["Deezer"]);
    let members = server.app("GET /api/v1/members", &kim, json!(null)).json();
    let ids: Vec<_> = members
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].clone())
        .collect();
    // Whether someone's scrobbler works is their own business.
    let first = json!({ "id": ids[0], "name": "Jon", "owner": false });
    assert_eq!(
        (members.as_array().unwrap().len(), &members[0]),
        (3, &first)
    );
    let remove = |cookie: &str, id: &Value| {
        let line = format!("DELETE /api/v1/members/{}", id.as_str().unwrap());
        server.app(&line, cookie, json!({}))
    };
    assert_eq!(remove(&kim, &ids[0]).code, 403);
    assert_eq!(remove(&jon, &ids[0]).code, 200);
    assert_eq!(server.me(&jon).code, 401);
    assert_eq!(remove(&owner, &ids[1]).code, 200);
    assert_eq!(remove(&owner, &ids[2]).code, 403);
}

#[test]
fn a_scrobbler_in_the_browser_may_ask_from_anywhere() {
    let server = Server::start();
    let answer = server.send(
        "OPTIONS /1/submit-listens",
        &["Origin: https://example.org"],
        "",
    );
    assert_eq!(answer.code, 204);
    for line in [
        "access-control-allow-origin: *",
        "access-control-allow-headers: authorization, content-type",
    ] {
        assert!(answer.head.contains(line), "{line}");
    }
    let wrong = server.scrobble("made up", &["Deezer"]);
    assert_eq!(wrong.code, 401);
    assert!(wrong.head.contains("access-control-allow-origin: *"));
    let token = server.send("GET /1/validate-token", &["Authorization: Token x"], "");
    assert_eq!((token.code, &token.json()["valid"]), (200, &json!(false)));
    let key = server.key(&server.owner());
    let key = format!("Authorization: Token {key}");
    assert_eq!(
        server.send("POST /1/submit-listens", &[&key], "{").code,
        400
    );
    let huge = " ".repeat(3 << 20);
    assert_eq!(
        server.send("POST /1/submit-listens", &[&key], &huge).code,
        413
    );
}

#[test]
fn someone_can_check_that_it_runs() {
    let answer = Server::start().send("GET /health", &[], "");
    assert_eq!((answer.code, answer.body.as_str()), (200, "ok"));
}

#[test]
fn the_league_travels_with_ranks_but_without_what_else_is_heard() {
    let server = Server::start();
    let mira = server.owner();
    let jon = server.friend(&mira, "Jon");
    let league = |cookie: &str| server.app("GET /api/v1/league", cookie, json!(null));
    let pick = |cookie: &str, song: &str| {
        server.app("POST /api/v1/league/picks", cookie, json!({ "song": song }))
    };
    for answer in [league(""), pick("", "mira vale/uferlicht")] {
        assert_eq!(answer.error(), (401, "signed-out".into()));
    }
    server.scrobble(&server.key(&mira), &["Deezer"]);
    let song = json!({
        "id": "mira vale/uferlicht", "title": "Uferlicht",
        "artists": [{ "id": "mira vale", "name": "Mira Vale" }], "album": "",
    });

    // Nobody else has a list yet, so nothing says whether they know the song.
    let seen = league(&mira).json();
    let problem = json!({ "reason": "unproven", "without_ranking": 1 });
    assert_eq!(seen["songs"], json!([{ "song": song, "problem": problem }]));
    let refused = pick(&mira, "mira vale/uferlicht");
    assert_eq!(refused.error(), (409, "not-possible".into()));
    let unknown = pick(&mira, "made up");
    assert_eq!(unknown.error(), (404, "unknown".into()));
    assert_eq!(pick(&mira, "").code, 404);
    let odd = server.app("POST /api/v1/league/picks", &mira, json!({ "title": 1 }));
    assert_eq!(odd.error(), (400, "unreadable".into()));

    // Jon knew it before this round. Mira learns that, but not on which rank it stands.
    server.scrobble_late(&server.key(&jon), &["Deezer"], 8);
    let seen = league(&mira).json();
    assert_eq!(seen["songs"][0]["problem"], json!({ "reason": "too-high" }));

    let lena = server.friend(&mira, "Lena");
    let seen = league(&lena).json();
    assert_eq!(seen["name"], "Song League");
    assert!(seen["zone"].as_str().unwrap().starts_with("UTC"));
    assert_eq!(seen["today"].as_str().unwrap().len(), 10);
    assert_eq!((&seen["picks"], &seen["songs"]), (&json!([]), &json!([])));
    let members = json!([
        { "name": "Jon", "me": false, "owner": false, "points": 0 },
        { "name": "Lena", "me": true, "owner": false, "points": 0 },
        { "name": "Mira", "me": false, "owner": true, "points": 0 },
    ]);
    assert_eq!(seen["members"], members);
    for list in seen["lists"].as_array().unwrap() {
        assert_ne!(list["member"], json!(1));
        assert_eq!(list["size"], json!(1));
        assert_eq!(list["ranks"], json!({}));
    }
}
