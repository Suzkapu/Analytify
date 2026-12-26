//! The last answers of a source survive a restart, for one account at a time.

use analytify_core::{
    Account, Album, Answer, Art, Artist, ArtistRef, Basis, Completeness, Content, Coverage,
    CoverageResult, Date, Moment, Owner, Period, Play, PlayLog, PlayTime, Playlist, PlaylistSong,
    Question, Ranking, Service, Shelf, SourceId, Track,
};
use analytify_storage::{Change, Engine, EngineShelf, MemoryEngine, contract::now};
use std::rc::Rc;

fn track(id: &str, album: &str) -> Rc<Track> {
    let title = format!("Title of {id}");
    let known = !album.is_empty();
    Rc::new(Track {
        id: id.into(),
        artists: vec![
            ArtistRef {
                id: "a1".into(),
                name: "Mira Vale".into(),
            },
            ArtistRef {
                id: "a2".into(),
                name: "Juno Falk".into(),
            },
        ],
        album: Rc::new(Album {
            id: album.into(),
            title: album.into(),
            artist: if known { "Mira Vale" } else { "" }.into(),
            released: known.then(|| Date::new(2024, 3, 1)),
            total: known.then_some(9),
            art: Art {
                image: known.then(|| "https://i.example/300".into()),
                ..Art::from_text(if known { album } else { &title })
            },
            url: known.then(|| "https://open.example/album".into()),
        }),
        title,
        seconds: 187,
        explicit: id == "s1",
        url: Some(format!("https://open.example/{id}")),
        isrc: Some("ATX012600001".into()),
    })
}

fn artist(id: &str) -> Artist {
    Artist {
        id: id.into(),
        name: "Mira Vale".into(),
        genres: Some(vec!["pop".into()]),
        art: Art {
            image: Some("https://i.example/a".into()),
            ..Art::from_text("Mira Vale")
        },
        url: None,
    }
}

fn ranking<T>(entries: Vec<Rc<T>>) -> Ranking<T> {
    Ranking {
        period: Period::SixMonths,
        captured: Moment::from_utc(1_778_747_400_123, 120),
        source: SourceId::Spotify,
        completeness: Completeness::Partial,
        basis: Basis::Reported,
        entries,
    }
}

fn playlist(id: &str) -> Playlist {
    Playlist {
        id: id.into(),
        name: format!("List {id}"),
        owner: Owner::Me,
        count: Some(3),
        favourites: id == "favourites",
        mark: Some("v1".into()),
        art: Art::from_text(&format!("List {id}")),
        url: None,
    }
}

fn content(songs: &[(&str, &str)]) -> Answer {
    let songs = songs
        .iter()
        .enumerate()
        .map(|(day, (id, album))| PlaylistSong {
            track: track(id, album),
            added: (day != 1).then(|| Date::new(2026, 5, day as u32 + 1)),
        });
    Answer::Content(Content {
        mark: Some("v1".into()),
        read: 1.5e12,
        songs: songs.collect(),
    })
}

fn plays() -> Answer {
    let at = Moment::from_utc(1_778_747_400_123, 120);
    let play = |id: &str, service| Play {
        source: SourceId::Spotify,
        id: format!("p-{id}"),
        track: track(id, "Ufer"),
        at,
        time: PlayTime::Ended,
        heard_ms: Some(1234),
        service,
    };
    let coverage = Coverage {
        source: SourceId::Spotify,
        start: Moment::from_utc(0, 0),
        end: at,
        result: CoverageResult::Gap,
    };
    let plays = vec![play("s1", Some(Service::Spotify)), play("s2", None)];
    Answer::Plays(PlayLog::new(plays, vec![coverage], at))
}

fn account(id: &str) -> Account {
    Account {
        source: SourceId::Spotify,
        id: id.into(),
        former: None,
    }
}

type Place = Rc<dyn Engine>;

fn open(place: &Place, id: &str) -> EngineShelf {
    now(EngineShelf::open(place.clone(), &account(id))).unwrap()
}

fn find(shelf: &EngineShelf, question: Question) -> Option<(f64, Answer)> {
    now(shelf.find(vec![question])).remove(0)
}

fn mix() -> Question {
    Question::Content("mix".into())
}

#[test]
fn every_answer_comes_back_as_it_was() {
    let place: Place = Rc::<MemoryEngine>::default();
    let mut lists = vec![playlist("favourites"), playlist("mix")];
    lists[1].owner = Owner::Other("Juno".into());
    lists[1].count = None;
    let mut shared = playlist("shared");
    shared.owner = Owner::SharedBy("Mira".into());
    lists.push(shared);
    // The same song twice, one without an album, and two songs that share an ID by accident.
    let songs = [
        ("s1", "Ufer"),
        ("s1", "Ufer"),
        ("s2", ""),
        ("unverified-x", "Ufer"),
        ("unverified-x", "Nacht"),
    ];
    let six = Period::SixMonths;
    let answers = [
        (
            Question::TopSongs(six),
            Answer::TopSongs(ranking(vec![track("s2", "Ufer"), track("s1", "Nacht")])),
        ),
        (
            Question::TopArtists(six),
            Answer::TopArtists(ranking(vec![Rc::new(artist("a2")), Rc::new(artist("a1"))])),
        ),
        (Question::Plays, plays()),
        (Question::Playlists, Answer::Playlists(lists)),
        (mix(), content(&songs)),
        (
            Question::Artist("a/1".into()),
            Answer::Artist(Some(artist("a/1"))),
        ),
        (Question::Artist("gone".into()), Answer::Artist(None)),
    ];
    let new = answers.iter().cloned().map(|(q, a)| (q, 1.8e12, a));
    now(open(&place, "me").put(new.collect()));
    // Thousands of songs would otherwise repeat the same few albums.
    let texts = now(place.scan("spotify/me/content/".into())).unwrap();
    assert_eq!(texts[0].1.matches("\"title\":\"Ufer\"").count(), 1);
    assert_eq!(texts[0].1.matches("\"title\":\"Nacht\"").count(), 1);

    let shelf = open(&place, "me");
    let mut questions: Vec<_> = answers.iter().map(|(q, _)| q.clone()).collect();
    questions.push(Question::TopSongs(Period::OneYear));
    let found = now(shelf.find(questions));
    assert_eq!(found.last(), Some(&None));
    for ((question, answer), found) in answers.into_iter().zip(found) {
        assert_eq!(found, Some((1.8e12, answer)), "{question:?}");
    }
}

#[test]
fn another_account_never_sees_or_leaves_anything() {
    let place: Place = Rc::<MemoryEngine>::default();
    now(open(&place, "me").put(vec![(mix(), 1.0, content(&[("s1", "Ufer")]))]));
    let other = open(&place, "other");
    assert_eq!(find(&other, mix()), None);
    assert_eq!(now(place.keys(String::new())).unwrap().len(), 0);
    now(other.put(vec![(mix(), 1.0, content(&[]))]));
    assert_eq!(find(&open(&place, "me"), mix()), None);
}

#[test]
fn a_playlist_goes_together_with_its_songs() {
    let place: Place = Rc::<MemoryEngine>::default();
    let shelf = open(&place, "me");
    let songs = |id: &str| {
        (
            Question::Content(id.into()),
            1.0,
            content(&[("s1", "Ufer")]),
        )
    };
    now(shelf.put(vec![songs("mix"), songs("a/b"), songs("left")]));
    let lists = Answer::Playlists(vec![playlist("mix"), playlist("a/b")]);
    now(shelf.put(vec![(Question::Playlists, 2.0, lists)]));
    let there = |id: &str| find(&shelf, Question::Content(id.into())).is_some();
    assert!(there("mix") && there("a/b") && !there("left"));
    now(shelf.forget(mix()));
    assert!(!there("mix") && there("a/b"));
}

#[test]
fn an_unreadable_answer_is_no_answer() {
    let place: Place = Rc::<MemoryEngine>::default();
    now(open(&place, "me").put(vec![(mix(), 1.0, content(&[("s1", "Ufer")]))]));
    let key = now(place.keys(String::new())).unwrap().remove(0);
    let text = now(place.read(vec![key.clone()]))
        .unwrap()
        .remove(0)
        .unwrap();
    // An album that is not there, another shape, and half a text.
    for broken in [
        text.replace("\"places\":[0", "\"places\":[7"),
        "{}".into(),
        text[..40].into(),
    ] {
        assert_ne!(broken, text);
        now(place.commit(vec![Change::Put(key.clone(), broken)])).unwrap();
        assert_eq!(find(&open(&place, "me"), mix()), None);
    }
}
