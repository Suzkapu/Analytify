//! Reads for someone who is not there, from a stand-in for Spotify on this computer. Every answer
//! is invented.

use analytify_core::{Date, Moment, MusicSource, Period, Retention, SourceError, SourceId};
use analytify_spotify::{Addresses, Clock, Grant, Keep, Unattended, whose};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    io::{Read, Write},
    net::TcpListener,
    rc::Rc,
    sync::mpsc::{Receiver, channel},
    thread,
};

const NOW: i64 = 1_777_802_400_000;

fn clock() -> Clock {
    Clock {
        now: || Moment::from_utc(NOW, 120),
        local: |text| (text == "early").then(|| Moment::from_utc(NOW - 1000, 120)),
    }
}

/// Gives these answers one after the other and tells what it was asked.
fn spotify(answers: Vec<(u16, Value)>) -> (Addresses, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let own = address.clone();
    let (tell, asked) = channel();
    thread::spawn(move || {
        for (code, body) in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let mut text = String::new();
            let mut part = [0; 4096];
            loop {
                let length = stream.read(&mut part).unwrap();
                text += &String::from_utf8_lossy(&part[..length]);
                let Some((head, body)) = text.split_once("\r\n\r\n") else {
                    continue;
                };
                let head = head.to_lowercase();
                let expected = head.split("content-length: ").nth(1);
                let expected = expected.and_then(|rest| rest.lines().next()?.parse().ok());
                if body.len() >= expected.unwrap_or(0) {
                    break;
                }
            }
            let body = body.to_string().replace("HOST", &own);
            let length = body.len();
            write!(
                stream,
                "HTTP/1.1 {code} X\r\nConnection: close\r\nContent-Length: {length}\r\n\r\n{body}"
            )
            .unwrap();
            let _ = tell.send(text);
        }
    });
    (Addresses::on_this_computer(&address).unwrap(), asked)
}

fn wait<T>(work: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    runtime.unwrap().block_on(work)
}

fn fresh() -> Grant {
    Grant {
        access: "open".into(),
        expires_ms: NOW + 3_600_000,
        ..Grant::new("client".into(), "first".into())
    }
}

type Saved = Rc<RefCell<Vec<Grant>>>;

fn source(addresses: Addresses, grant: Grant) -> (Unattended, Saved) {
    let saved = Saved::default();
    let keep = saved.clone();
    let keep: Keep = Rc::new(move |grant| {
        keep.borrow_mut().push(grant);
        Box::pin(std::future::ready(()))
    });
    (Unattended::new(addresses, clock(), grant, keep), saved)
}

fn token(refresh: Option<&str>) -> (u16, Value) {
    let body = json!({ "access_token": "next", "expires_in": 3600, "refresh_token": refresh });
    (200, body)
}

fn no_plays() -> (u16, Value) {
    (200, json!({ "items": [] }))
}

#[test]
fn plays_are_read_with_the_time_on_the_clock_of_the_server() {
    let play = json!({ "played_at": "early", "track": { "id": "a", "name": "Uferlicht" } });
    let (addresses, asked) = spotify(vec![(200, json!({ "items": [play] }))]);
    let (source, saved) = source(addresses, fresh());
    let log = wait(source.plays()).unwrap();
    assert_eq!(log.updated, Moment::from_utc(NOW, 120));
    assert_eq!(log.plays[0].at, Moment::from_utc(NOW - 1000, 120));
    let asked = asked.recv().unwrap().to_lowercase();
    assert!(asked.starts_with("get /v1/me/player/recently-played?limit=50 "));
    assert!(asked.contains("authorization: bearer open\r\n"), "{asked}");
    assert!(saved.borrow().is_empty());
}

#[test]
fn an_expired_key_is_renewed_and_the_new_one_kept() {
    for (given, expected) in [(Some("second"), "second"), (None, "first")] {
        let (addresses, asked) = spotify(vec![token(given), no_plays(), no_plays()]);
        // It has to last for the next request, so the last minute does not count.
        let grant = Grant {
            expires_ms: NOW + 60_000,
            ..fresh()
        };
        let (source, saved) = source(addresses, grant);
        wait(source.plays()).unwrap();
        let renewal = asked.recv().unwrap();
        assert!(renewal.starts_with("POST /api/token "), "{renewal}");
        let form = "client_id=client&grant_type=refresh_token&refresh_token=first";
        assert!(renewal.ends_with(form), "{renewal}");
        assert!(asked.recv().unwrap().contains("Bearer next\r\n"));
        let kept = Grant {
            access: "next".into(),
            expires_ms: NOW + 3_600_000,
            ..Grant::new("client".into(), expected.into())
        };
        assert_eq!(*saved.borrow(), [kept]);
        // The next question uses it.
        wait(source.plays()).unwrap();
        assert!(asked.recv().unwrap().contains("Bearer next\r\n"));
    }
}

#[test]
fn a_withdrawn_permission_asks_to_connect_again() {
    let refused = (400, json!({ "error": "invalid_grant" }));
    let (addresses, _asked) = spotify(vec![refused]);
    let (source, saved) = source(addresses, Grant::new("client".into(), "old".into()));
    assert_eq!(wait(source.plays()).err(), Some(SourceError::Reconnect));
    assert!(saved.borrow().is_empty());
}

#[test]
fn a_short_problem_is_asked_again() {
    let (addresses, _asked) = spotify(vec![(500, json!({})), no_plays()]);
    let (source, _) = source(addresses, fresh());
    assert!(wait(source.plays()).is_ok());
}

#[test]
fn rankings_are_read_for_every_period_and_page() {
    let track = |id: &str| json!({ "id": id, "name": id });
    let periods = [
        (Period::FourWeeks, "short_term"),
        (Period::SixMonths, "medium_term"),
        (Period::OneYear, "long_term"),
    ];
    for (period, range) in periods {
        let (addresses, asked) = spotify(vec![
            (
                200,
                json!({ "items": [track("a")], "next": "HOST/v1/more", "total": 2 }),
            ),
            (200, json!({ "items": [track("b")], "total": 2 })),
        ]);
        let (source, _) = source(addresses, fresh());
        let today = source.today();
        assert_eq!(today, Date::new(2026, 5, 3));
        assert_eq!(source.ranking_dates(period), [today]);
        let songs = wait(source.top_songs(period, today)).unwrap();
        let ids: Vec<_> = songs.entries.iter().map(|song| song.id.as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(
            (songs.period, songs.captured),
            (period, Moment::from_utc(NOW, 120))
        );
        let first = asked.recv().unwrap();
        let expected = format!("GET /v1/me/top/tracks?time_range={range}&limit=50 ");
        assert!(first.starts_with(&expected), "{first}");
        assert!(asked.recv().unwrap().starts_with("GET /v1/more "));
    }
    let artist = json!({ "id": "m", "name": "Mira Vale" });
    let (addresses, asked) = spotify(vec![(200, json!({ "items": [artist] }))]);
    let (source, _) = source(addresses, fresh());
    let artists = wait(source.top_artists(Period::OneYear, source.today())).unwrap();
    assert_eq!(artists.entries[0].name, "Mira Vale");
    assert!(asked.recv().unwrap().starts_with("GET /v1/me/top/artists?"));
    // Spotify only knows today.
    let yesterday = source.today().plus(-1);
    let unsupported = Some(SourceError::Unsupported);
    let songs = wait(source.top_songs(Period::OneYear, yesterday));
    assert_eq!(songs.err(), unsupported);
    let artists = wait(source.top_artists(Period::OneYear, yesterday));
    assert_eq!(artists.err(), unsupported);
}

#[test]
fn the_key_never_goes_to_another_address() {
    let next = "http://elsewhere.example/v1/me/top/tracks";
    let answer = json!({ "items": [{ "id": "a", "name": "a" }], "next": next });
    let (addresses, _asked) = spotify(vec![(200, answer)]);
    let (source, _) = source(addresses, fresh());
    let songs = wait(source.top_songs(Period::OneYear, source.today()));
    assert_eq!(songs.err(), Some(SourceError::Denied));
    assert!(Addresses::on_this_computer("http://127.0.0.1:80").is_some());
    for far in [
        "http://elsewhere.example",
        "http://127.0.0.1.example",
        "",
        "127.0.0.1:80",
    ] {
        assert!(Addresses::on_this_computer(far).is_none(), "{far}");
    }
}

#[test]
fn an_account_is_named_by_its_permanent_id() {
    let me = json!({ "id": "old", "account_id": "permanent" });
    let (addresses, asked) = spotify(vec![(200, me.clone()), (200, me)]);
    let account = wait(whose(&addresses, "shown")).unwrap();
    assert_eq!(account.source, SourceId::Spotify);
    assert_eq!(
        (account.id.as_str(), account.former.as_deref()),
        ("permanent", Some("old"))
    );
    let first = asked.recv().unwrap();
    assert!(first.starts_with("GET /v1/me "));
    assert!(first.contains("Bearer shown\r\n"), "{first}");
    let (source, _) = source(addresses, fresh());
    assert_eq!(wait(source.account()), Ok(account));

    for (answer, error) in [
        ((200, json!({ "id": "old" })), SourceError::Unsupported),
        (
            (200, json!({ "id": "", "account_id": "x" })),
            SourceError::Denied,
        ),
        ((401, json!({})), SourceError::Reconnect),
    ] {
        let (addresses, _asked) = spotify(vec![answer]);
        assert_eq!(wait(whose(&addresses, "shown")), Err(error));
    }
}

#[test]
fn what_is_collected_may_be_kept_and_nothing_else_is_offered() {
    let (addresses, _asked) = spotify(vec![]);
    let (source, _) = source(addresses, fresh());
    let can = source.capabilities();
    let rules = can.storage;
    let kept = [rules.song_rankings, rules.artist_rankings, rules.plays];
    assert_eq!(kept, [Retention::Unlimited; 3]);
    assert_eq!(rules.playlists, Retention::Denied);
    assert!(can.history && !can.playlists && !can.games && !can.analysis);
    assert_eq!(
        wait(source.playlists()).err(),
        Some(SourceError::Unsupported)
    );
    let songs = wait(source.playlist_songs("mix"));
    assert_eq!(songs.err(), Some(SourceError::Unsupported));
}

#[test]
fn a_grant_survives_a_restart_and_is_never_shown() {
    let text = serde_json::to_string(&fresh()).unwrap();
    assert_eq!(serde_json::from_str::<Grant>(&text).unwrap(), fresh());
    // This is how the app hands it over.
    let new = serde_json::from_str::<Grant>(r#"{"client":"c","refresh":"r"}"#);
    assert_eq!(new.unwrap(), Grant::new("c".into(), "r".into()));
    let shown = format!("{:?}", fresh());
    assert!(shown.starts_with("Grant"));
    assert!(
        !shown.contains("open") && !shown.contains("first"),
        "{shown}"
    );
}
