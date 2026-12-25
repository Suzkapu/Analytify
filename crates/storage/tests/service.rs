//! The service of a play decides whether it may give points, so it must survive being saved.

use analytify_core::*;
use analytify_storage::*;
use std::rc::Rc;

fn wait<T>(task: impl Future<Output = T>) -> T {
    let mut task = std::pin::pin!(task);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match task.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("the memory answers at once"),
    }
}

fn library() -> Library {
    let account = Account {
        source: SourceId::Scrobbler,
        id: "me".into(),
        former: None,
    };
    let rules = StorageRules {
        plays: Retention::Unlimited,
        ..Default::default()
    };
    wait(Library::open(
        Rc::new(MemoryEngine::default()),
        account,
        rules,
    ))
    .unwrap()
}

fn archive(plays: Vec<PlayRecord>) -> Archive {
    let mut archive = Archive::new("scrobbler", "me");
    archive.plays = plays;
    archive.items = vec![Item::Song(SongRecord {
        id: "a".into(),
        title: "Uferlicht".into(),
        ..Default::default()
    })];
    archive
}

fn play(second: i64, time: &str, service: Option<&str>) -> PlayRecord {
    PlayRecord {
        at: Moment::from_utc(1_777_788_000_000 + second * 1000, 120).into(),
        song: "a".into(),
        time: time.into(),
        heard_ms: Some(200_000),
        service: service.map(String::from),
        ..Default::default()
    }
}

#[test]
fn every_service_is_read_back_as_it_was_saved() {
    let all = [
        (Service::Spotify, "spotify"),
        (Service::YoutubeMusic, "youtube-music"),
        (Service::AppleMusic, "apple-music"),
        (Service::Deezer, "deezer"),
        (Service::Tidal, "tidal"),
        (Service::AmazonMusic, "amazon-music"),
        (Service::Soundcloud, "soundcloud"),
        (Service::Qobuz, "qobuz"),
        (Service::Bandcamp, "bandcamp"),
    ];
    let first = library();
    let plays = all.iter().enumerate();
    let plays = plays.map(|(n, (_, name))| play(n as i64 * 1000, "started", Some(name)));
    wait(first.import(archive(plays.collect()))).unwrap();
    let now = Moment::new(Date::new(2026, 5, 14), 12, 0);
    let mut log = wait(first.plays(now)).unwrap();
    let services: Vec<_> = log.plays.iter().rev().filter_map(|p| p.service).collect();
    assert_eq!(services, all.map(|(service, _)| service));

    // The way through the app writes the same names.
    let second = library();
    log.coverage.clear();
    wait(second.keep_plays(&log, Origin::Device)).unwrap();
    let names: Vec<_> = wait(second.export()).unwrap().plays;
    let names: Vec<_> = names.iter().filter_map(|p| p.service.as_deref()).collect();
    assert_eq!(names, all.map(|(_, name)| name));
}

#[test]
fn a_play_without_a_known_service_stays_without_one() {
    let library = library();
    let plays = vec![
        play(0, "started", None),
        play(1000, "started", Some("from-a-newer-version")),
    ];
    wait(library.import(archive(plays))).unwrap();
    let now = Moment::new(Date::new(2026, 5, 14), 12, 0);
    let log = wait(library.plays(now)).unwrap();
    assert!(log.plays.iter().all(|play| play.service.is_none()));
    // What an older version cannot name is still not lost.
    let text = wait(library.export()).unwrap().to_text();
    assert!(text.contains("from-a-newer-version"));
    // Plays that were saved before this field existed look the same as ever.
    assert_eq!(text.matches("\"service\"").count(), 1);
}

#[test]
fn a_second_delivery_can_name_the_service() {
    let library = library();
    wait(library.import(archive(vec![play(0, "started", None)]))).unwrap();
    wait(library.import(archive(vec![play(200, "ended", Some("deezer"))]))).unwrap();
    // This one no longer changes anything.
    wait(library.import(archive(vec![play(200, "ended", Some("tidal"))]))).unwrap();
    let plays = wait(library.export()).unwrap().plays;
    assert_eq!(plays.len(), 1);
    assert_eq!(plays[0].service.as_deref(), Some("deezer"));
}

/// Imports both one after the other, or together, and says which service the one play ends up with.
fn joined(first: PlayRecord, second: PlayRecord, together: bool) -> Option<String> {
    let library = library();
    let batches = if together {
        vec![vec![first, second]]
    } else {
        vec![vec![first], vec![second]]
    };
    for plays in batches {
        wait(library.import(archive(plays))).unwrap();
    }
    let mut plays = wait(library.export()).unwrap().plays;
    assert_eq!(plays.len(), 1);
    plays.remove(0).service
}

/// A play that could be from Spotify must not give points, whichever delivery came first.
#[test]
fn spotify_wins_when_two_deliveries_contradict_each_other() {
    let started = |service| play(0, "started", service);
    let ended = |service| play(200, "ended", service);
    for together in [false, true] {
        for other in [None, Some("deezer")] {
            let spotify = Some("spotify");
            let mut pairs = vec![
                (started(other), started(spotify)),
                (started(spotify), started(other)),
            ];
            if !together {
                // One delivery with two different times has two plays.
                pairs.push((started(other), ended(spotify)));
                pairs.push((started(spotify), ended(other)));
            }
            for (first, second) in pairs {
                let service = joined(first, second, together);
                assert_eq!(service.as_deref(), spotify, "{other:?} {together}");
            }
        }
        let (first, second) = (started(Some("deezer")), started(Some("tidal")));
        let service = joined(first, second, together);
        assert_eq!(service.as_deref(), Some("deezer"));
    }
}
