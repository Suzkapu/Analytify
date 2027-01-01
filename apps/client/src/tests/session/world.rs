//! Spotify and the server of the website for the whole app. Everything they say is invented.

use crate::{
    app::App,
    server::{Fault, Question, Server, Way},
    tests::office::Office,
};
use analytify_platform::{
    Store,
    pretend::{self, Reply, Request},
    read, write,
};
use analytify_stage::{Page, open_app};
use analytify_storage::contract::now as wait;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub const CLIENT: &str = "0123456789abcdef0123456789abcdef";
/// Without a device every number is the same, so this is what each sign-in has to bring back.
const STATE: &str = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc";
const WEBSITE: &str = "http://127.0.0.1:8080/api/v1";

/// Everything outside the app.
pub struct World {
    pub office: Rc<Office>,
    /// What Spotify was asked, such as `GET /v1/me`.
    asked: RefCell<Vec<String>>,
    /// What was sent to Spotify, in the same order.
    sent: RefCell<Vec<String>>,
    /// Answers in place of the usual ones, by the start of what is asked.
    instead: RefCell<Vec<(String, Reply)>>,
    /// Whether covers stay on their way until `let_go`.
    pub slow_covers: Cell<bool>,
}

fn link(kind: &str, id: &str) -> Value {
    json!({ "spotify": format!("https://open.spotify.com/{kind}/{id}") })
}

fn artist() -> Value {
    json!({"id": "a1", "name": "Lina Nord", "external_urls": link("artist", "a1"), "images": []})
}

pub fn song(id: &str, name: &str) -> Value {
    json!({"id": id, "uri": format!("spotify:track:{id}"), "name": name, "artists": [artist()],
        "duration_ms": 187_000, "explicit": false, "external_urls": link("track", id),
        "album": {"id": "b1", "name": "Ufer", "artists": [artist()], "images": [],
            "release_date": "2024-03", "total_tracks": 9, "external_urls": link("album", "b1")}})
}

pub fn token(scope: &str) -> Reply {
    let token = json!({"access_token": "access-me", "expires_in": 3600.0,
        "refresh_token": "refresh-me", "scope": scope});
    Some((200, token.to_string()))
}

fn page(items: &[Value]) -> Value {
    json!({"items": items, "next": null, "total": items.len()})
}

fn usual(asked: &str) -> Value {
    let (question, _) = asked.split_once('?').unwrap_or((asked, ""));
    match question {
        "GET /v1/me" => json!({"id": "mira", "account_id": "me"}),
        "GET /v1/me/top/tracks" => page(&[song("s1", "Hafenkran")]),
        "GET /v1/me/top/artists" => page(&[artist()]),
        "GET /v1/me/player/recently-played" => {
            let play = json!({"track": song("s1", "Hafenkran"),
                "played_at": "2026-05-14T11:00:00Z"});
            json!({ "items": [play], "next": null })
        }
        "GET /v1/me/tracks" => json!({"items": [], "next": null, "total": 7}),
        "GET /v1/me/playlists" => page(&[json!({"id": "mix", "name": "Night Drive",
            "owner": {"id": "mira", "display_name": "Mira"}, "snapshot_id": "one",
            "items": {"total": 2}, "images": [], "external_urls": link("playlist", "mix")})]),
        "GET /v1/playlists/mix" => json!({"snapshot_id": "one"}),
        "GET /v1/playlists/mix/items" => {
            let entry = |song| json!({"added_at": "2026-05-01T08:00:00Z", "item": song});
            page(&[
                entry(song("s1", "Hafenkran")),
                entry(song("s2", "Regenbogen")),
            ])
        }
        "GET /v1/artists" => json!({"artists": [artist()]}),
        "POST /v1/me/playlists" => json!({"id": "copy", "external_urls": link("playlist", "copy")}),
        "POST /v1/playlists/copy/items" => json!({"snapshot_id": "two"}),
        _ => panic!("nobody expects {asked}"),
    }
}

impl World {
    pub fn new() -> Rc<Self> {
        let world = Rc::new(Self {
            office: Office::new(),
            asked: RefCell::default(),
            sent: RefCell::default(),
            instead: RefCell::default(),
            slow_covers: Cell::default(),
        });
        let here = world.clone();
        pretend::answer_with(move |request| here.answer(request));
        world
    }

    /// From now on Spotify answers this whenever the question starts like that.
    /// A `$` stands for the end.
    pub fn answers(&self, asked: &str, reply: Reply) {
        self.instead.borrow_mut().insert(0, (asked.into(), reply));
    }

    pub fn refuses(&self, asked: &str, status: u16) {
        self.answers(asked, Some((status, "{}".into())));
    }

    /// Everything is as usual again.
    pub fn recovers(&self) {
        self.instead.take();
    }

    /// What Spotify was asked since the last look.
    pub fn asked(&self) -> Vec<String> {
        self.sent.take();
        self.asked.take()
    }

    /// What was sent to an address of Spotify since the last look at the questions.
    pub fn sent(&self, asked: &str) -> Vec<String> {
        let (all, sent) = (self.asked.borrow(), self.sent.borrow());
        let both = all.iter().zip(sent.iter());
        let both = both.filter(|(one, _)| one.starts_with(asked));
        both.map(|(_, sent)| sent.clone()).collect()
    }

    /// What a test wants to be answered here.
    fn instead(&self, asked: &str) -> Option<Reply> {
        let instead = self.instead.borrow();
        let found = instead
            .iter()
            .find(|(start, _)| format!("{asked}$").starts_with(start));
        found.map(|(_, reply)| reply.clone())
    }

    fn answer(&self, request: &Request) -> Reply {
        if let Some(path) = request.url.strip_prefix(WEBSITE) {
            return self.ask_office(request, path);
        }
        if request.url.starts_with("https://i.example/") {
            // Covers are public, so nobody has to show who they are.
            assert_eq!(request.key, None);
            let asked = format!("PICTURE {}", request.url);
            let reply = self.instead(&asked).expect("a cover for this test");
            self.asked.borrow_mut().push(asked);
            self.sent.borrow_mut().push(String::new());
            if self.slow_covers.get() {
                pretend::hold("i.example");
            }
            return reply;
        }
        let token = request.url == "https://accounts.spotify.com/api/token";
        let asked = if token {
            "TOKEN".to_string()
        } else {
            let path = request.url.strip_prefix("https://api.spotify.com");
            let path = path.unwrap_or_else(|| panic!("nobody may ask {}", request.url));
            assert_eq!(request.key.as_deref(), Some("access-me"), "{path}");
            format!("{} {path}", request.way)
        };
        self.asked.borrow_mut().push(asked.clone());
        self.sent.borrow_mut().push(request.body.clone());
        if let Some(reply) = self.instead(&asked) {
            return reply;
        }
        if token {
            return self::token("user-top-read");
        }
        Some((200, usual(&asked).to_string()))
    }

    fn ask_office(&self, request: &Request, path: &str) -> Reply {
        let way = match request.way {
            "GET" => Way::Get,
            "POST" => Way::Post,
            "PUT" => Way::Put,
            "DELETE" => Way::Delete,
            way => panic!("{way}"),
        };
        let answer = wait(self.office.ask(Question {
            way,
            path: path.into(),
            key: request.key.clone(),
            body: request.body.clone(),
        }));
        let refusal = |status, name| Some((status, json!({ "error": name }).to_string()));
        match answer {
            Ok(text) => Some((200, text)),
            Err(Fault::Offline) => None,
            Err(Fault::Missing) => Some((404, "<!doctype html>".into())),
            Err(Fault::SignedOut) => refusal(401, "signed-out"),
            Err(Fault::StartedOver) => refusal(409, "started-over"),
            Err(Fault::Reconnect) => refusal(403, "reconnect"),
            Err(Fault::Denied) => refusal(403, "denied"),
            Err(Fault::OtherAccount) => refusal(403, "other-account"),
            Err(Fault::Full) => refusal(507, "full"),
            Err(Fault::TryLater | Fault::Storage) => refusal(503, "try-later"),
        }
    }
}

/// What the browser comes back with, such as `code=invented`, once it is sent to Spotify.
pub fn comes_back(with: &str) {
    write(
        Store::Tab,
        "browser.answer",
        &format!("{with}&state={STATE}"),
    )
    .unwrap();
}

/// The person closes the browser, so nothing comes back.
pub fn stays_away() {
    analytify_platform::remove(Store::Tab, "browser.answer");
}

/// The page of Spotify that the app opened last.
pub fn visited() -> String {
    read(Store::Tab, "browser.visited").unwrap_or_default()
}

/// The app starts, on an address of its own.
pub fn start(path: &str) -> Page {
    open_app(App, path)
}

/// Signs in on a new device.
pub fn signed_in() -> Page {
    let mut page = start("/setup");
    page.fill("client-id", CLIENT);
    comes_back("code=invented");
    page.submit("Accept the terms and connect Spotify");
    page
}

/// The address without what is open there.
pub fn place(page: &Page) -> String {
    let address = page.address();
    address.split('?').next().unwrap_or_default().to_string()
}

/// Goes to a part of the settings from anywhere.
pub fn open_settings(page: &mut Page, part: &str) {
    page.press_in("a", "Settings");
    let links = page.texts("main a");
    let found = links.iter().position(|link| link.starts_with(part));
    page.press_nth("main a", found.expect(part));
}

/// Looks at the songs and the plays of today, which the app keeps if it may.
pub fn look_around(page: &mut Page) {
    for tab in ["History", "Stats"] {
        page.press_in(".tabs a", tab);
        assert!(page.text().contains("Hafenkran"), "{}", page.text());
    }
}

/// The app stays open for so long.
pub fn minutes_pass(page: &mut Page, minutes: usize) {
    for _ in 0..minutes {
        page.meanwhile(pretend::a_minute_passes);
    }
}
