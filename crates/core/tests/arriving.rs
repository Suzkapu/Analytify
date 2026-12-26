//! A long list goes on where it stopped when someone leaves its page and comes back.

use analytify_core::{
    Album, Arrived, Art, Artist, Capabilities, Date, MusicSource, Pending, Period, PlayLog,
    Playlist, PlaylistSong, Ranking, RecentSource, Source, SourceError, Track, ready,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll, Wake, Waker},
};

type Songs = Vec<PlaylistSong>;

fn song(id: usize) -> PlaylistSong {
    let album = Album {
        id: "a".into(),
        title: "Demo".into(),
        artist: "Demo".into(),
        released: None,
        total: None,
        art: Art::default(),
        url: None,
    };
    let track = Track {
        id: id.to_string(),
        title: "Demo".into(),
        artists: vec![],
        album: Rc::new(album),
        seconds: 1,
        explicit: false,
        url: None,
        isrc: None,
    };
    PlaylistSong {
        track: Rc::new(track),
        added: None,
    }
}

/// Sends a list of three songs one by one, each time the test says so.
#[derive(Default, Clone)]
struct Slow {
    asked: Rc<Cell<usize>>,
    sent: Rc<Cell<usize>>,
    broken: Rc<Cell<bool>>,
    waiting: Rc<RefCell<Option<Waker>>>,
}

impl Slow {
    fn send(&self, songs: usize) {
        self.sent.set(songs);
        if let Some(waker) = self.waiting.take() {
            waker.wake();
        }
    }
}

impl MusicSource for Slow {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }
    fn today(&self) -> Date {
        Date::new(2026, 5, 14)
    }
    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        vec![]
    }
    fn top_songs(&self, _: Period, _: Date) -> Pending<Ranking<Track>> {
        ready(Err(SourceError::Unsupported))
    }
    fn top_artists(&self, _: Period, _: Date) -> Pending<Ranking<Artist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn plays(&self) -> Pending<PlayLog> {
        ready(Err(SourceError::Unsupported))
    }
    fn playlists(&self) -> Pending<Vec<Playlist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn playlist_songs(&self, _: &str) -> Pending<Songs> {
        ready(Err(SourceError::Unsupported))
    }
    fn playlist_songs_arriving(&self, _: &str, arrived: Arrived) -> Pending<Songs> {
        self.asked.set(self.asked.get() + 1);
        let (slow, mut songs) = (self.clone(), Vec::new());
        Box::pin(std::future::poll_fn(move |context| {
            if slow.broken.get() {
                return Poll::Ready(Err(SourceError::Offline));
            }
            while songs.len() < slow.sent.get() {
                songs.push(song(songs.len()));
                arrived(&songs);
            }
            if songs.len() == 3 {
                return Poll::Ready(Ok(songs.clone()));
            }
            *slow.waiting.borrow_mut() = Some(context.waker().clone());
            Poll::Pending
        }))
    }
}

thread_local! { static NOW: Cell<f64> = const { Cell::new(0.0) }; }

/// Someone who looks at the list.
struct Screen {
    list: Pending<Songs>,
    seen: Rc<Cell<usize>>,
    woken: Arc<Woken>,
}

#[derive(Default)]
struct Woken(AtomicUsize);

impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

impl Screen {
    fn open(source: &RecentSource, id: &str) -> Self {
        let seen = Rc::new(Cell::new(0));
        let show = seen.clone();
        let arrived: Arrived = Rc::new(move |songs| show.set(songs.len()));
        Self {
            list: source.playlist_songs_arriving(id, arrived),
            seen,
            woken: Arc::default(),
        }
    }

    /// How many songs it shows. The whole list is an answer, not only a beginning.
    fn look(&mut self) -> (usize, Option<Result<usize, SourceError>>) {
        let waker = Waker::from(self.woken.clone());
        let answer = match self.list.as_mut().poll(&mut Context::from_waker(&waker)) {
            Poll::Ready(answer) => Some(answer.map(|songs| songs.len())),
            Poll::Pending => None,
        };
        (self.seen.get(), answer)
    }

    fn woken(&self) -> usize {
        self.woken.0.load(Ordering::Relaxed)
    }
}

fn start() -> (Slow, RecentSource) {
    NOW.set(1.8e12);
    let live = Slow::default();
    let source = RecentSource::new(Source::new(live.clone()), || NOW.get(), None);
    (live, source)
}

#[test]
fn coming_back_shows_the_beginning_at_once_and_loads_only_the_rest() {
    let (live, source) = start();
    let mut first = Screen::open(&source, "a");
    assert_eq!(first.look(), (0, None));
    live.send(2);
    assert_eq!(first.look(), (2, None));
    let seen = first.seen.clone();
    drop(first);

    let mut second = Screen::open(&source, "a");
    assert_eq!(second.look(), (2, None));
    live.send(3);
    assert_eq!(second.look(), (3, Some(Ok(3))));
    assert_eq!(live.asked.get(), 1);
    // The page that was left hears nothing more.
    assert_eq!(seen.get(), 2);
    // From now on it is an answer like any other.
    assert_eq!(Screen::open(&source, "a").look(), (0, Some(Ok(3))));
    assert_eq!(live.asked.get(), 1);
}

#[test]
fn two_pages_share_one_list_and_both_hear_about_it() {
    let (live, source) = start();
    let (mut one, mut two) = (Screen::open(&source, "a"), Screen::open(&source, "a"));
    assert_eq!((one.look(), two.look()), ((0, None), (0, None)));
    live.send(3);
    assert_eq!((one.woken(), two.woken()), (1, 1));
    assert_eq!(one.look(), (3, Some(Ok(3))));
    assert_eq!(two.look(), (3, Some(Ok(3))));
    assert_eq!(live.asked.get(), 1);
}

#[test]
fn every_playlist_has_its_own_beginning() {
    let (live, source) = start();
    let mut one = Screen::open(&source, "a");
    live.send(1);
    one.look();
    Screen::open(&source, "b").look();
    assert_eq!(live.asked.get(), 2);
}

#[test]
fn a_failure_an_old_beginning_and_a_refresh_start_over() {
    let (live, source) = start();
    live.send(1);
    let mut screen = Screen::open(&source, "a");
    screen.look();
    live.broken.set(true);
    assert_eq!(screen.look(), (1, Some(Err(SourceError::Offline))));
    live.broken.set(false);
    let mut screen = Screen::open(&source, "a");
    assert_eq!(screen.look(), (1, None));
    assert_eq!(live.asked.get(), 2);

    // The playlist may be a different one by now.
    NOW.set(NOW.get() + 5.0 * 60_000.0);
    let mut late = Screen::open(&source, "a");
    late.look();
    assert_eq!(live.asked.get(), 3);

    source.refresh();
    Screen::open(&source, "a").look();
    assert_eq!(live.asked.get(), 4);
    // The end of a list from before the refresh is not kept for later.
    live.send(3);
    assert_eq!(late.look(), (3, Some(Ok(3))));
    Screen::open(&source, "a").look();
    assert_eq!(live.asked.get(), 4);
}
