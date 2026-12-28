//! Talks to a real server on this computer. Every person and song is invented.

mod common;

use analytify_core::SourceError;
use analytify_server::{House, Office, serve};
use analytify_storage::{Archive, MemoryEngine};
use common::*;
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
        let name = self.json()["error"].as_str().map(String::from);
        (self.code, name.unwrap_or_else(|| self.body.clone()))
    }
}

struct Server {
    address: SocketAddr,
    fake: Fake,
    office: Office,
}

impl Server {
    fn start() -> Self {
        Self::with(false)
    }

    fn with(friends: bool) -> Self {
        let fake = Fake::default();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build();
        let runtime = runtime.unwrap();
        let provider = fake.clone();
        let office = Office::open(move || {
            let clock = provider.clone();
            let clock = Rc::new(move || clock.moment());
            let engine = Rc::<MemoryEngine>::default();
            Ok(House::new(engine, Rc::new(provider), clock).with_friends(friends))
        });
        let office = office.unwrap();
        let listener = runtime.block_on(tokio::net::TcpListener::bind("127.0.0.1:0"));
        let listener = listener.unwrap();
        let address = listener.local_addr().unwrap();
        let own = office.clone();
        std::thread::spawn(move || runtime.block_on(serve(listener, own)));
        Self {
            address,
            fake,
            office,
        }
    }

    fn send(&self, line: &str, headers: &[&str], body: &str) -> Answer {
        let mut stream = TcpStream::connect(self.address).unwrap();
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

    fn app(&self, line: &str, key: &str, body: &str) -> Answer {
        let key = format!("Authorization: Bearer {key}");
        self.send(line, &[&key, "Content-Type: application/json"], body)
    }

    fn connect(&self, access: &str) -> Answer {
        let body = json!({ "access": access }).to_string();
        self.app("POST /api/v1/devices", "", &body)
    }

    fn device(&self, name: &str) -> String {
        let answer = self.connect(&format!("access-{name}"));
        answer.json()["key"].as_str().unwrap().into()
    }

    fn status(&self, key: &str) -> Value {
        self.app("GET /api/v1/status", key, "").json()
    }

    fn rounds(&self) -> bool {
        let runtime = tokio::runtime::Builder::new_current_thread().build();
        runtime.unwrap().block_on(self.office.start_rounds())
    }
}

#[test]
fn a_device_signs_in_exchanges_and_leaves() {
    let server = Server::start();
    assert_eq!(server.send("GET /health", &[], "").body, "ok");
    let key = server.device("mira");
    let status = server.status(&key);
    assert_eq!(status["collecting"], json!(null));
    let marks = server.app("GET /api/v1/marks", &key, "");
    assert!(
        marks.head.contains("cache-control: no-store"),
        "{}",
        marks.head
    );
    let marks = marks.json();
    assert_eq!(marks["marks"], json!({}));
    let generation = marks["generation"].as_str().unwrap();
    assert_eq!(status["generation"], generation);

    let mut archive = Archive::new("spotify", "id-mira");
    archive.plays = vec![analytify_storage::PlayRecord {
        at: analytify_core::Moment::from_utc(NOON, 120).into(),
        song: "a".into(),
        ..Default::default()
    }];
    archive.items = vec![analytify_storage::Item::Song(
        analytify_storage::SongRecord {
            id: "a".into(),
            title: "Uferlicht".into(),
            ..Default::default()
        },
    )];
    let line = format!("POST /api/v1/parts/{generation}/2026-05");
    let answer = server.app(&line, &key, &archive.to_text());
    assert_eq!(answer.code, 200, "{}", answer.body);
    assert!(answer.head.contains("content-type: application/json"));
    assert_eq!(Archive::parse(&answer.body).unwrap().plays, archive.plays);
    // Another device sends nothing and gets the same.
    let other = server.device("mira");
    assert_eq!(server.app(&line, &other, "").body, answer.body);
    assert_eq!(
        server.app(&line, &key, "{}").error(),
        (400, "unreadable".into())
    );

    assert_eq!(server.app("DELETE /api/v1/device", &key, "").code, 200);
    assert_eq!(
        server.app(&line, &key, "").error(),
        (401, "signed-out".into())
    );
    assert_eq!(server.app("DELETE /api/v1/data", &other, "").code, 200);
    assert_eq!(
        server.app(&line, &other, "").error(),
        (409, "started-over".into())
    );
    let marks = server.app("GET /api/v1/marks", &other, "").json();
    assert_eq!(marks["marks"], json!({}));
}

#[test]
fn collecting_is_switched_on_and_off() {
    let server = Server::start();
    let key = server.device("mira");
    let on = |grant: &str| server.app("PUT /api/v1/collecting", &key, grant);
    assert_eq!(on("odd").error(), (400, "unreadable".into()));
    assert_eq!(
        on(&server.fake.grant("jon")).error(),
        (403, "other-account".into())
    );
    assert_eq!(on("mira/void").error(), (403, "reconnect".into()));
    assert_eq!(on(&server.fake.grant("mira")).code, 200);
    assert!(server.rounds());
    // The round runs next to the requests.
    let collected = || server.status(&key)["collecting"]["last_ms"] == NOON;
    assert!((0..100).any(|_| collected() || {
        std::thread::sleep(std::time::Duration::from_millis(10));
        false
    }));
    let expected = json!({
        "since_ms": NOON, "last_ms": NOON, "next_ms": NOON + HOUR, "problem": null,
    });
    assert_eq!(server.status(&key)["collecting"], expected);
    assert_eq!(server.app("DELETE /api/v1/collecting", &key, "").code, 200);
    assert_eq!(server.status(&key)["collecting"], json!(null));
}

#[test]
fn a_slow_answer_holds_nobody_up() {
    let server = Server::start();
    let (mira, jon) = (server.device("mira"), server.device("jon"));
    let grant = server.fake.grant("mira");
    server.app("PUT /api/v1/collecting", &mira, &grant);
    server.fake.with(|w| w.paused = true);
    assert!(server.rounds());
    assert_eq!(server.status(&jon)["collecting"], json!(null));
    assert_eq!(server.status(&mira)["collecting"]["last_ms"], json!(null));
    server.fake.with(|w| w.paused = false);
}

#[test]
fn problems_at_the_provider_are_named() {
    let server = Server::start();
    assert_eq!(server.connect("stolen").error(), (403, "reconnect".into()));
    for (error, code, name) in [
        (SourceError::Denied, 403, "denied"),
        (SourceError::Offline, 503, "try-later"),
        (SourceError::Busy, 503, "try-later"),
    ] {
        server.fake.with(|w| w.error = Some(error));
        let answer = server.connect("access-mira");
        assert_eq!(answer.error(), (code, name.into()));
    }
}

#[test]
fn odd_requests_are_refused() {
    let server = Server::start();
    let key = server.device("mira");
    let bearer = format!("Authorization: Bearer {key}");
    // Another page could make a browser send this.
    let form = server.send("DELETE /api/v1/data", &[&bearer], "");
    assert_eq!(form.error(), (415, "not-json".into()));
    for header in ["Authorization: Basic x", "Authorization: Bearer", "X: y"] {
        let answer = server.send("GET /api/v1/status", &[header], "");
        assert_eq!(answer.error(), (401, "signed-out".into()), "{header}");
    }
    let unread = server.app("POST /api/v1/devices", "", "{}");
    assert_eq!(unread.error(), (400, "unreadable".into()));
    assert_eq!(server.app("GET /api/v1/nothing", &key, "").code, 404);
    // Three megabytes are a busy month, twenty are none.
    let line = "POST /api/v1/parts/x/2026-05";
    let busy = server.app(line, &key, &" ".repeat(3_000_000));
    assert_eq!(busy.error(), (409, "started-over".into()));
    assert_eq!(server.app(line, &key, &" ".repeat(20_000_000)).code, 413);
}

impl Server {
    fn wish(&self, key: &str, wish: Value) -> Answer {
        self.app("POST /api/v1/friends", key, &wish.to_string())
    }

    fn circle(&self, key: &str) -> Value {
        self.app("GET /api/v1/friends", key, "").json()
    }

    /// A device of someone who has chosen a name.
    fn guest(&self, name: &str) -> String {
        let key = self.device(name);
        let wish = json!({ "do": "introduce", "name": name });
        assert_eq!(self.wish(&key, wish).code, 200);
        key
    }

    fn link(&self, key: &str) -> String {
        let answer = self.wish(key, json!({ "do": "invite" })).json();
        answer["link"].as_str().expect("a link").into()
    }
}

#[test]
fn friends_are_switched_off_unless_the_server_says_otherwise() {
    let server = Server::start();
    let key = server.device("mira");
    let off = (404, "switched-off".to_string());
    let answer = server.app("GET /api/v1/friends", &key, "");
    assert_eq!(answer.error(), off);
    assert_eq!(server.wish(&key, json!({ "do": "invite" })).error(), off);
}

#[test]
fn two_people_become_friends_and_part_again() {
    let server = Server::with(true);
    let mira = server.device("mira");
    let empty = json!({ "me": null, "friends": [], "invitations": [], "blocked": [] });
    assert_eq!(server.circle(&mira), empty);
    let picture = "https://pictures.example/mira.jpg";
    let wish = json!({ "do": "introduce", "name": "Mira", "picture": picture });
    assert_eq!(server.wish(&mira, wish).json(), json!({}));
    let jon = server.guest("jon");

    let link = server.link(&mira);
    let circle = server.circle(&mira);
    assert_eq!(circle["invitations"][0]["until_ms"], NOON + 7 * DAY);
    let look = server.wish(&jon, json!({ "do": "look", "link": link }));
    assert_eq!(look.json(), json!({ "name": "Mira", "picture": picture }));
    let accept = json!({ "do": "accept", "link": link });
    for _ in 0..2 {
        assert_eq!(server.wish(&jon, accept.clone()).json(), json!({}));
    }
    let friend = server.circle(&jon)["friends"][0].clone();
    assert_eq!(
        (&friend["name"], &friend["since_ms"]),
        (&"Mira".into(), &NOON.into())
    );
    assert_eq!(friend["id"], server.circle(&mira)["me"]["id"]);
    // Nobody learns the Spotify ID of someone else.
    let both = [server.circle(&jon), server.circle(&mira)].map(|c| c.to_string());
    assert!(!both.concat().contains("id-"), "{both:?}");

    let id = &friend["id"];
    assert_eq!(
        server.wish(&jon, json!({ "do": "remove", "id": id })).code,
        200
    );
    assert_eq!(server.circle(&mira)["friends"], json!([]));
    assert_eq!(
        server.wish(&jon, json!({ "do": "block", "id": id })).code,
        200
    );
    assert_eq!(server.circle(&jon)["blocked"][0]["name"], "Mira");
    let again = json!({ "do": "look", "link": server.link(&mira) });
    let unknown = (409, "unknown".to_string());
    assert_eq!(server.wish(&jon, again.clone()).error(), unknown);
    assert_eq!(
        server.wish(&jon, json!({ "do": "unblock", "id": id })).code,
        200
    );
    assert_eq!(server.wish(&jon, again).code, 200);
}

#[test]
fn links_are_renewed_cancelled_and_declined() {
    let server = Server::with(true);
    let (mira, jon) = (server.guest("mira"), server.guest("jon"));
    let refused = |key: &str, wish: Value| server.wish(key, wish).error().1;
    let old = server.link(&mira);
    let id = server.circle(&mira)["invitations"][0]["id"].clone();
    let new = server
        .wish(&mira, json!({ "do": "renew", "id": id }))
        .json();
    assert_eq!(
        refused(&jon, json!({ "do": "accept", "link": old })),
        "cancelled"
    );
    let decline = json!({ "do": "decline", "link": new["link"] });
    assert_eq!(server.wish(&jon, decline.clone()).code, 200);
    assert_eq!(refused(&jon, decline), "used");
    let next = server.link(&mira);
    assert_eq!(
        refused(&jon, json!({ "do": "look", "link": next })),
        "declined"
    );
    assert_eq!(
        refused(&mira, json!({ "do": "look", "link": next })),
        "yourself"
    );
    let id = server.circle(&mira)["invitations"][0]["id"].clone();
    assert_eq!(
        server.wish(&mira, json!({ "do": "cancel", "id": id })).code,
        200
    );
    assert_eq!(server.circle(&mira)["invitations"], json!([]));

    let late = server.link(&jon);
    server.fake.later(7 * DAY);
    assert_eq!(
        refused(&mira, json!({ "do": "accept", "link": late })),
        "expired"
    );
    for _ in 0..20 {
        server.link(&jon);
    }
    assert_eq!(refused(&jon, json!({ "do": "invite" })), "too-many");
    let name = json!({ "do": "introduce", "name": "" });
    assert_eq!(refused(&jon, name), "bad-name");
    let picture = json!({ "do": "introduce", "name": "Jon", "picture": "http://a" });
    assert_eq!(refused(&jon, picture), "bad-picture");
    assert_eq!(
        refused(&server.device("ada"), json!({ "do": "invite" })),
        "no-face"
    );
    for odd in [
        json!({}),
        json!({ "do": "everything" }),
        json!({ "do": "look" }),
    ] {
        assert_eq!(server.wish(&jon, odd).error(), (400, "unreadable".into()));
    }
    assert_eq!(refused("nobody", json!({ "do": "invite" })), "signed-out");
}

#[test]
fn friends_stay_after_signing_out_and_go_with_the_data() {
    let server = Server::with(true);
    let (mira, jon) = (server.guest("mira"), server.guest("jon"));
    let accept = json!({ "do": "accept", "link": server.link(&mira) });
    assert_eq!(server.wish(&jon, accept).code, 200);
    assert_eq!(server.app("DELETE /api/v1/device", &mira, "").code, 200);
    assert_eq!(server.circle(&jon)["friends"][0]["name"], "mira");
    let mira = server.device("mira");
    assert_eq!(server.circle(&mira)["friends"][0]["name"], "jon");
    assert_eq!(server.app("DELETE /api/v1/data", &mira, "").code, 200);
    assert_eq!(server.circle(&jon)["friends"], json!([]));
    assert_eq!(server.circle(&mira)["me"], json!(null));
}
