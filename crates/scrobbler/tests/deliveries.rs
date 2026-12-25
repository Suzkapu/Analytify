//! Every song, person and address here is invented. The shapes follow what the scrobblers send.

use analytify_core::{Moment, Play, PlayTime, Service, SourceId};
use analytify_scrobbler::{Delivery, Refused, read};
use serde_json::{Value, json};

/// Some morning in May, in seconds.
const NOW: i64 = 1_777_788_000;

fn at_home(_: i64) -> i16 {
    120
}

fn send(kind: &str, payload: Value) -> Result<Delivery, Refused> {
    let body = json!({ "listen_type": kind, "payload": payload }).to_string();
    read(&body, NOW * 1000, at_home)
}

fn listen(artist: &str, title: &str, info: Value) -> Value {
    json!({
        "listened_at": NOW - 600,
        "track_metadata": {
            "artist_name": artist, "track_name": title, "additional_info": info,
        },
    })
}

/// The one play of a delivery that has nothing wrong with it.
fn only(listen: Value) -> Play {
    let delivery = send("single", json!([listen])).unwrap();
    assert_eq!((delivery.plays.len(), delivery.skipped), (1, 0));
    delivery.plays[0].clone()
}

fn service(info: Value) -> Option<Service> {
    only(listen("Mira Vale", "Uferlicht", info)).service
}

fn song(artist: &str, title: &str) -> String {
    only(listen(artist, title, json!({}))).track.id.clone()
}

#[test]
fn a_play_from_the_browser_arrives_complete() {
    let play = only(json!({
        "listened_at": NOW - 600,
        "track_metadata": {
            "artist_name": " Mira Vale ",
            "track_name": "Uferlicht",
            "release_name": "Nordwind",
            "additional_info": {
                "submission_client": "Web Scrobbler",
                "music_service_name": "YouTube Music",
                "origin_url": "https://music.youtube.com/watch?v=invented",
                "duration": 201,
                "isrc": "at-x01-26-00001",
            },
        },
    }));
    assert_eq!(play.source, SourceId::Scrobbler);
    assert_eq!(play.service, Some(Service::YoutubeMusic));
    assert_eq!(play.at, Moment::from_utc((NOW - 600) * 1000, 120));
    assert_eq!((play.time, play.heard_ms), (PlayTime::Started, None));
    let track = &play.track;
    assert_eq!((track.title.as_str(), track.seconds), ("Uferlicht", 201));
    assert_eq!(track.artists[0].name, "Mira Vale");
    assert_eq!(track.album.title, "Nordwind");
    assert_eq!(track.album.artist, "Mira Vale");
    assert_eq!(track.album.id, "mira vale/nordwind");
    assert_eq!(track.isrc.as_deref(), Some("ATX012600001"));
}

#[test]
fn a_play_without_an_album_has_none() {
    let play = only(listen("Mira Vale", "Uferlicht", json!({})));
    assert_eq!(play.track.album.id, "");
    assert_eq!(play.track.album.title, "");
    assert_eq!((play.track.seconds, play.heard_ms), (0, None));
}

#[test]
fn both_ways_to_write_a_length_are_understood() {
    let with = |info| only(listen("Mira Vale", "Uferlicht", info));
    let exact = with(json!({ "duration_ms": 201_900, "duration_played_ms": 95_500 }));
    assert_eq!((exact.track.seconds, exact.heard_ms), (201, Some(95_500)));
    let seconds = with(json!({ "duration": 201, "duration_played": 95 }));
    assert_eq!(
        (seconds.track.seconds, seconds.heard_ms),
        (201, Some(95_000))
    );
    // Nonsense in a detail does not cost the play.
    let nonsense = with(json!({ "duration": "long", "duration_played": -5 }));
    assert_eq!((nonsense.track.seconds, nonsense.heard_ms), (0, None));
}

#[test]
fn the_service_is_recognised_by_its_name_or_address() {
    for (name, expected) in [
        ("YouTube Music", Service::YoutubeMusic),
        ("YT Music", Service::YoutubeMusic),
        ("Apple Music", Service::AppleMusic),
        ("Deezer", Service::Deezer),
        ("TIDAL", Service::Tidal),
        ("Amazon Music", Service::AmazonMusic),
        ("SoundCloud", Service::Soundcloud),
        ("Qobuz", Service::Qobuz),
        ("Bandcamp", Service::Bandcamp),
    ] {
        assert_eq!(
            service(json!({ "music_service_name": name })),
            Some(expected)
        );
        assert_eq!(service(json!({ "media_player": name })), Some(expected));
    }
    for (address, expected) in [
        ("music.youtube.com", Service::YoutubeMusic),
        ("music.apple.com", Service::AppleMusic),
        ("deezer.com", Service::Deezer),
        ("tidal.com", Service::Tidal),
        ("music.amazon.com", Service::AmazonMusic),
        ("soundcloud.com", Service::Soundcloud),
        ("qobuz.com", Service::Qobuz),
        ("bandcamp.com", Service::Bandcamp),
    ] {
        assert_eq!(service(json!({ "music_service": address })), Some(expected));
    }
}

#[test]
fn any_trace_of_spotify_makes_it_a_spotify_play() {
    for trace in [
        json!({ "music_service": "spotify.com" }),
        json!({ "music_service_name": "Spotify Embed" }),
        json!({ "media_player": "Spotify" }),
        json!({ "submission_client": "Some Spotify importer" }),
        json!({ "music_service_name": "YouTube Music", "media_player": "Spotify" }),
        json!({ "music_service_name": "Deezer", "origin_url": "https://open.SPOTIFY.com/track/x" }),
        json!({ "music_service_name": "Deezer", "spotify_id": "https://example.org/x" }),
    ] {
        assert_eq!(service(trace.clone()), Some(Service::Spotify), "{trace}");
    }
    let empty = json!({ "music_service_name": "Deezer", "spotify_id": "" });
    assert_eq!(service(empty), Some(Service::Deezer));
}

#[test]
fn a_service_that_is_not_certain_stays_unknown() {
    for unclear in [
        json!({}),
        json!({ "media_player": "Chrome" }),
        json!({ "music_service_name": "YouTube" }),
        json!({ "music_service": "youtube.com" }),
        json!({ "music_service_name": 7 }),
        json!({ "origin_url": "https://music.youtube.com/watch?v=invented" }),
        // Two answers that contradict each other.
        json!({ "music_service": "deezer.com", "music_service_name": "Tidal" }),
        json!({ "music_service_name": "Radio", "media_player": "Deezer" }),
    ] {
        assert_eq!(service(unclear.clone()), None, "{unclear}");
    }
    // A browser says nothing against the service that runs in it.
    let browser = json!({ "music_service_name": "Deezer", "media_player": "Chrome" });
    assert_eq!(service(browser), Some(Service::Deezer));
}

/// Two friends hear the same song in two services that spell it differently.
#[test]
fn the_same_song_has_the_same_id_for_everyone() {
    let id = song("Mira Vale", "Uferlicht");
    assert_eq!(id, "mira vale/uferlicht");
    for (artist, title) in [
        ("MIRA  VALE", " uferlicht "),
        ("Mira Vale, Jon Fell", "Uferlicht"),
        ("Mira Vale & Jon Fell", "Uferlicht"),
        ("Mira Vale; Jon Fell", "Uferlicht"),
        ("Mira Vale feat. Jon Fell", "Uferlicht"),
        ("Mira Vale ft. Jon Fell", "Uferlicht"),
        ("Mira Vale", "Uferlicht (feat. Jon Fell)"),
        ("Mira Vale", "Uferlicht [ft. Jon Fell]"),
        ("Mira Vale", "Uferlicht (Featuring Jon Fell)"),
        ("Mira Vale", "Uferlicht feat. Jon Fell"),
    ] {
        assert_eq!(song(artist, title), id, "{artist} / {title}");
    }
}

#[test]
fn different_songs_keep_different_ids() {
    let id = song("Mira Vale", "Uferlicht");
    for (artist, title) in [
        ("Mira Vale", "Uferlicht (Live)"),
        ("Mira Vale", "Uferlicht (feat. Jon Fell) [Remix]"),
        ("Jon Fell", "Uferlicht"),
        ("Mira", "Vale/Uferlicht"),
    ] {
        assert_ne!(song(artist, title), id, "{artist} / {title}");
    }
    assert_eq!(
        song("Mira Vale", "Uferlicht (feat. Jon Fell) [Remix]"),
        song("Mira Vale", "Uferlicht [Remix]")
    );
    // Words that only look like the mark for a guest.
    assert_eq!(song("Drift", "Feather (Feats)"), "drift/feather (feats)");
    assert_eq!(song("Drift", "Open (feat. Jon"), "drift/open");
    // A name made of nothing but separators is still a name.
    assert_eq!(song("&", ","), "&/,");
    assert_eq!(song(", x", "(feat. y)"), ", x/(feat. y)");
    // A slash cannot move the border between artist and title.
    assert_eq!(song("A/B", "C"), "a b/c");
}

#[test]
fn what_is_playing_right_now_is_not_a_play_yet() {
    let now =
        json!([{ "track_metadata": { "artist_name": "Mira Vale", "track_name": "Uferlicht" } }]);
    let delivery = send("playing_now", now).unwrap();
    assert_eq!((delivery.plays.len(), delivery.skipped), (0, 0));
}

#[test]
fn one_bad_entry_does_not_cost_the_others() {
    let good = || listen("Mira Vale", "Uferlicht", json!({}));
    let at = |seconds: Value| {
        let mut listen = good();
        listen["listened_at"] = seconds;
        listen
    };
    let payload = json!([
        good(),
        {},
        7,
        listen("", "Uferlicht", json!({})),
        listen("Mira Vale", "  ", json!({})),
        listen("/", "Uferlicht", json!({})),
        at(json!("yesterday")),
        at(json!(null)),
        // Before there were scrobblers, and further ahead than a clock can be wrong.
        at(json!(1_033_410_599)),
        at(json!(NOW + 301)),
        at(json!(i64::MAX)),
        at(json!(1_033_410_600)),
        at(json!(NOW + 300)),
    ]);
    let delivery = send("import", payload).unwrap();
    assert_eq!((delivery.plays.len(), delivery.skipped), (3, 10));
}

#[test]
fn a_delivery_that_cannot_be_read_is_refused() {
    let read = |body: &str| read(body, NOW * 1000, at_home);
    for body in ["", "[]", "{", "{}", r#"{"listen_type":"single"}"#] {
        assert_eq!(read(body), Err(Refused::Unreadable), "{body}");
    }
    assert_eq!(send("other", json!([])), Err(Refused::Unreadable));
    assert_eq!(send("import", json!([])).unwrap().plays, []);
    let many = |count| json!(vec![listen("Mira Vale", "Uferlicht", json!({})); count]);
    assert_eq!(send("import", many(1000)).unwrap().plays.len(), 1000);
    assert_eq!(send("import", many(1001)), Err(Refused::TooMany));
}

#[test]
fn the_offset_belongs_to_the_moment_of_the_play() {
    let mut summer = listen("Mira Vale", "Uferlicht", json!({}));
    summer["listened_at"] = json!(NOW - 1000);
    let body = json!({ "listen_type": "import", "payload": [summer, listen("a", "b", json!({}))] });
    let offset = |ms: i64| if ms == (NOW - 1000) * 1000 { 120 } else { 60 };
    let plays = read(&body.to_string(), NOW * 1000, offset).unwrap().plays;
    let offsets: Vec<_> = plays.iter().map(|p| p.at.offset_minutes).collect();
    assert_eq!(offsets, [120, 60]);
    assert_ne!(plays[0].id, plays[1].id);
}
