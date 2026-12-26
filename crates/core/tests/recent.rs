//! Going back and forth does not ask the source again, everything else does.

use analytify_core::{
    Album, Arrived, Art, Artist, Capabilities, Date, MusicSource, NewPlaylist, Obstacle, Pending,
    Period, PlayLog, Playlist, PlaylistSong, Ranking, RecentSource, Source, SourceError, Track,
    ready,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    task::{Context, Poll, Waker},
};

thread_local! { static NOW: Cell<f64> = const { Cell::new(0.0) }; }

const MINUTE: f64 = 60_000.0;
/// In minutes.
const DAY: f64 = 24.0 * 60.0;

fn later(minutes: f64) {
    NOW.set(NOW.get() + minutes * MINUTE);
}

/// Counts what it is asked, and can hold an answer back.
#[derive(Default, Clone)]
struct Counting {
    asked: Rc<RefCell<Vec<String>>>,
    offline: Rc<Cell<bool>>,
    slow: Rc<Cell<bool>>,
}

impl Counting {
    fn hear<T: 'static>(&self, what: String, answer: T) -> Pending<T> {
        self.asked.borrow_mut().push(what);
        if self.offline.get() {
            return ready(Err(SourceError::Offline));
        }
        let slow = self.slow.clone();
        let mut answer = Some(answer);
        Box::pin(std::future::poll_fn(move |_| {
            if slow.get() {
                return Poll::Pending;
            }
            Poll::Ready(Ok(answer.take().unwrap()))
        }))
    }
}

impl MusicSource for Counting {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            copies: true,
            ..Default::default()
        }
    }
    fn obstacle(&self, _: &Track) -> Option<Obstacle> {
        Some(Obstacle::LocalFile)
    }
    fn today(&self) -> Date {
        Date::parse("2026-05-14").unwrap()
    }
    fn refresh(&self) {
        self.asked.borrow_mut().push("refresh".into());
    }
    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        vec![self.today()]
    }
    fn top_songs(&self, _: Period, _: Date) -> Pending<Ranking<Track>> {
        self.asked.borrow_mut().push("songs".into());
        ready(Err(SourceError::Busy))
    }
    fn top_artists(&self, _: Period, _: Date) -> Pending<Ranking<Artist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn plays(&self) -> Pending<PlayLog> {
        ready(Err(SourceError::Unsupported))
    }
    fn playlists(&self) -> Pending<Vec<Playlist>> {
        self.hear("lists".into(), vec![])
    }
    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        self.hear(id.into(), vec![])
    }
    fn playlist_songs_arriving(&self, id: &str, arrived: Arrived) -> Pending<Vec<PlaylistSong>> {
        arrived(&[]);
        self.hear(format!("arriving {id}"), vec![])
    }
    fn artists(&self, ids: &[String]) -> Pending<Vec<Artist>> {
        // Nobody knows the artist "gone".
        let known = ids.iter().filter(|id| *id != "gone").map(|id| Artist {
            id: id.clone(),
            name: id.clone(),
            genres: None,
            art: Art::default(),
            url: None,
        });
        self.hear(format!("artists {}", ids.join("+")), known.collect())
    }
    fn create_playlist(&self, _: &str) -> Pending<NewPlaylist> {
        let (id, url) = ("new".into(), None);
        self.hear("create".into(), NewPlaylist { id, url })
    }
    fn add_to_playlist(&self, _: &str, _: &[Rc<Track>]) -> Pending<()> {
        self.hear("add".into(), ())
    }
}

fn poll<T>(pending: &mut Pending<T>) -> Poll<Result<T, SourceError>> {
    pending
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
}

fn wait<T>(mut pending: Pending<T>) -> Result<T, SourceError> {
    match poll(&mut pending) {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("nothing waits here"),
    }
}

fn start() -> (Counting, RecentSource) {
    NOW.set(1.8e12);
    let live = Counting::default();
    let source = RecentSource::new(Source::new(live.clone()), || NOW.get(), None);
    (live, source)
}

impl Counting {
    /// What was asked since the last look.
    fn heard(&self) -> String {
        self.asked.take().join(" ")
    }
}

#[test]
fn a_recent_answer_is_repeated_for_five_minutes() {
    let (live, source) = start();
    wait(source.playlist_songs("a")).unwrap();
    later(4.9);
    wait(source.playlist_songs("a")).unwrap();
    assert_eq!(live.heard(), "arriving a");
    wait(source.playlist_songs("b")).unwrap();
    assert_eq!(live.heard(), "arriving b");
    later(0.1);
    wait(source.playlist_songs("a")).unwrap();
    assert_eq!(live.heard(), "arriving a");
    // The clock of the device was set back.
    later(-60.0);
    wait(source.playlist_songs("a")).unwrap();
    assert_eq!(live.heard(), "arriving a");
}

#[test]
fn a_list_that_arrives_in_parts_is_remembered_as_a_whole() {
    let (live, source) = start();
    let parts = Rc::new(Cell::new(0));
    let count = || -> Arrived {
        let parts = parts.clone();
        Rc::new(move |_| parts.set(parts.get() + 1))
    };
    wait(source.playlist_songs_arriving("a", count())).unwrap();
    assert_eq!((live.heard(), parts.get()), ("arriving a".into(), 1));
    wait(source.playlist_songs_arriving("a", count())).unwrap();
    wait(source.playlist_songs("a")).unwrap();
    assert_eq!((live.heard(), parts.get()), (String::new(), 1));
}

#[test]
fn every_artist_is_asked_for_once() {
    let (live, source) = start();
    let ask = |ids: &[&str]| {
        let ids: Vec<_> = ids.iter().map(|id| id.to_string()).collect();
        let answer = wait(source.artists(&ids)).unwrap();
        answer.into_iter().map(|a| a.id).collect::<Vec<_>>()
    };
    assert_eq!(ask(&["a", "gone"]), ["a"]);
    assert_eq!(live.heard(), "artists a+gone");
    // Pictures hardly ever change, and every artist counts towards the limit of the source.
    later(60.0);
    assert_eq!(ask(&["b", "a", "gone"]), ["b", "a"]);
    assert_eq!(live.heard(), "artists b");
    assert_eq!(ask(&["a", "b"]), ["a", "b"]);
    assert_eq!(live.heard(), "");
    source.refresh();
    live.heard();
    // A refresh is for the lists. Asking for hundreds of pictures again would use up the source.
    ask(&["a"]);
    assert_eq!(live.heard(), "");
    later(7.0 * DAY);
    ask(&["a"]);
    assert_eq!(live.heard(), "artists a");
}

#[test]
fn everything_else_comes_straight_from_the_source() {
    let (live, source) = start();
    assert_eq!(source.capabilities(), live.capabilities());
    assert_eq!(source.ranking_dates(Period::OneYear), [live.today()]);
    let art = Art::from_text("Demo");
    let album = Album {
        id: "a".into(),
        title: "Demo".into(),
        artist: "Demo".into(),
        released: None,
        total: None,
        art,
        url: None,
    };
    let song = Track {
        id: "s".into(),
        title: "Demo".into(),
        artists: vec![],
        album: Rc::new(album),
        seconds: 1,
        explicit: false,
        url: None,
        isrc: None,
    };
    assert_eq!(source.obstacle(&song), Some(Obstacle::LocalFile));
}

#[test]
fn a_failure_is_never_repeated() {
    let (live, source) = start();
    live.offline.set(true);
    assert!(wait(source.playlists()).is_err());
    live.offline.set(false);
    assert!(wait(source.playlists()).is_ok());
    assert_eq!(live.heard(), "lists lists");
    let day = source.today();
    for _ in 0..2 {
        let answer = wait(source.top_songs(Period::OneYear, day));
        assert_eq!(answer, Err(SourceError::Busy));
    }
    assert_eq!(live.heard(), "songs songs");
}

#[test]
fn asking_for_something_new_reaches_the_source() {
    let (live, source) = start();
    wait(source.playlists()).unwrap();
    source.refresh();
    wait(source.playlists()).unwrap();
    assert_eq!(live.heard(), "lists refresh lists");
}

#[test]
fn an_answer_from_before_the_refresh_does_not_come_back() {
    let (live, source) = start();
    live.slow.set(true);
    let mut old = source.playlists();
    assert!(poll(&mut old).is_pending());
    source.refresh();
    live.slow.set(false);
    assert!(poll(&mut old).is_ready());
    live.heard();
    wait(source.playlists()).unwrap();
    assert_eq!(live.heard(), "lists");
}

#[test]
fn a_new_copy_shows_up_among_the_playlists() {
    let (live, source) = start();
    wait(source.playlists()).unwrap();
    wait(source.create_playlist("Mix")).unwrap();
    wait(source.playlists()).unwrap();
    assert_eq!(live.heard(), "lists create lists");
    wait(source.playlist_songs("new")).unwrap();
    wait(source.add_to_playlist("new", &[])).unwrap();
    wait(source.playlist_songs("new")).unwrap();
    wait(source.playlists()).unwrap();
    assert_eq!(live.heard(), "arriving new add arriving new lists");
}
