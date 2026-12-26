//! What a screen shows while it loads, and how often it asks.

use analytify_core::{
    Artist, Capabilities, Date, MusicSource, Pending, Period, PlayLog, Playlist, PlaylistSong,
    Ranking, Source, SourceError, Track, ready,
};
use analytify_ui::{Language, Loaded, Preferences, Status, provide_ui, use_load};
use dioxus::prelude::*;
use std::{
    cell::{Cell, RefCell},
    pin::pin,
    rc::Rc,
    task::{Context, Poll, Waker},
};

/// Repeats which playlist it was asked for. It can keep someone waiting.
#[derive(Clone, Default)]
struct Echo {
    asked: Rc<RefCell<Vec<String>>>,
    slow: Rc<Cell<bool>>,
    broken: Rc<Cell<bool>>,
    /// Someone knows an older answer: the playlist "old". It can be slow, too.
    old: Rc<Cell<Option<Old>>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Old {
    AtOnce,
    /// The device has to look for it.
    Soon,
}

/// Knows only what was there before.
struct Before(Old);

impl MusicSource for Before {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }
    fn today(&self) -> Date {
        Date::parse("2026-05-14").unwrap()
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
    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        if id != "old" {
            return ready(Err(SourceError::Unsupported));
        }
        let mut soon = self.0 == Old::Soon;
        Box::pin(std::future::poll_fn(move |context| {
            if std::mem::take(&mut soon) {
                context.waker().wake_by_ref();
                return Poll::Pending;
            }
            Poll::Ready(Ok(vec![]))
        }))
    }
}

impl MusicSource for Echo {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }
    fn today(&self) -> Date {
        Date::parse("2026-05-14").unwrap()
    }
    fn refresh(&self) {
        self.asked.borrow_mut().push("refresh".into());
    }
    fn remembered(&self) -> Option<Source> {
        Some(Source::new(Before(self.old.get()?)))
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
    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        self.asked.borrow_mut().push(id.into());
        if self.broken.get() {
            return ready(Err(SourceError::Offline));
        }
        let (slow, gone, busy) = (self.slow.clone(), id == "gone", id == "busy");
        Box::pin(std::future::poll_fn(move |_| match (slow.get(), gone) {
            (true, _) => Poll::Pending,
            (_, true) => Poll::Ready(Err(SourceError::Denied)),
            _ if busy => Poll::Ready(Err(SourceError::Busy)),
            _ => Poll::Ready(Ok(vec![])),
        }))
    }
}

/// The parts of the screen that the test looks at and changes.
#[derive(Clone, Copy)]
struct Inside {
    source: Signal<Source>,
    returned: Signal<u32>,
    id: Signal<String>,
    songs: Loaded<Vec<PlaylistSong>>,
}

#[derive(Clone)]
struct Start {
    source: Echo,
    id: &'static str,
    /// What the very first picture of the page showed.
    first: Rc<Cell<Option<Status>>>,
    inside: Rc<Cell<Option<Inside>>>,
}

fn app(start: Start) -> Element {
    let source = Source::new(start.source.clone());
    let ui = provide_ui(Preferences::default, || Language::En, || true, || source);
    let id = use_signal(|| start.id.to_string());
    let songs = use_load(
        move || id.read().clone(),
        |source, id: &String| source.playlist_songs(id),
    );
    if start.first.get().is_none() {
        start.first.set(Some(*songs.status.peek()));
    }
    let source = ui.source;
    let returned = ui.returned;
    start.inside.set(Some(Inside {
        source,
        returned,
        id,
        songs,
    }));
    rsx! {}
}

struct Page {
    dom: VirtualDom,
    start: Start,
}

impl Page {
    fn open(source: &Echo, id: &'static str) -> Self {
        let start = Start {
            source: source.clone(),
            id,
            first: Rc::default(),
            inside: Rc::default(),
        };
        let mut dom = VirtualDom::new_with_props(app, start.clone());
        dom.rebuild_in_place();
        let mut page = Self { dom, start };
        page.settle();
        page
    }

    /// Lets everything run that does not wait.
    fn settle(&mut self) {
        let mut context = Context::from_waker(Waker::noop());
        while pin!(self.dom.wait_for_work()).poll(&mut context).is_ready() {
            self.dom
                .render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        }
    }

    fn change(&mut self, change: impl FnOnce(Inside)) {
        let inside = self.start.inside.get().unwrap();
        self.dom.in_runtime(|| change(inside));
        self.settle();
    }

    fn shows_something(&self) -> bool {
        self.start.inside.get().unwrap().songs.data.peek().is_some()
    }

    fn status(&mut self) -> Status {
        *self.start.inside.get().unwrap().songs.status.peek()
    }
}

fn heard(source: &Echo) -> String {
    source.asked.take().join(" ")
}

#[test]
fn a_known_answer_shows_with_the_first_picture_and_is_asked_for_once() {
    let source = Echo::default();
    let mut page = Page::open(&source, "a");
    assert_eq!(page.start.first.get(), Some(Status::Ready));
    assert_eq!(page.status(), Status::Ready);
    assert_eq!(heard(&source), "a");
}

#[test]
fn a_slow_answer_and_a_refusal_arrive_later() {
    let source = Echo::default();
    source.slow.set(true);
    let mut page = Page::open(&source, "a");
    assert_eq!(page.start.first.get(), Some(Status::Loading));
    assert_eq!(page.status(), Status::Loading);
    assert_eq!(heard(&source), "a");

    source.slow.set(false);
    let mut page = Page::open(&source, "gone");
    assert_eq!(page.status(), Status::Failed(SourceError::Denied));
    assert_eq!(heard(&source), "gone");
}

#[test]
fn another_selection_another_source_and_a_retry_ask_again() {
    let source = Echo::default();
    let mut page = Page::open(&source, "a");
    heard(&source);
    page.change(|mut inside| inside.id.set("b".into()));
    assert_eq!(heard(&source), "b");
    page.change(|inside| inside.songs.retry());
    assert_eq!(heard(&source), "refresh b");
    let other = Echo::default();
    page.change(|mut inside| inside.source.set(Source::new(other.clone())));
    assert_eq!((heard(&source), heard(&other)), (String::new(), "b".into()));
}

#[test]
fn coming_back_asks_again_unless_the_source_wants_to_be_left_alone() {
    let source = Echo::default();
    for (id, asked) in [("a", "a a"), ("gone", "gone gone"), ("busy", "busy")] {
        let mut page = Page::open(&source, id);
        page.change(|mut inside| inside.returned += 1);
        assert_eq!(heard(&source), asked);
    }
    let mut page = Page::open(&source, "busy");
    page.change(|mut inside| inside.returned += 1);
    page.change(|inside| inside.songs.retry());
    page.change(|mut inside| inside.id.set("a".into()));
    page.change(|mut inside| inside.returned += 1);
    assert_eq!(heard(&source), "busy refresh busy a a");
}

#[test]
fn what_is_remembered_shows_until_the_answer_is_there() {
    for old in [Old::AtOnce, Old::Soon] {
        let source = Echo::default();
        source.old.set(Some(old));
        source.slow.set(true);
        let mut page = Page::open(&source, "old");
        assert!(page.shows_something());
        assert_eq!(page.status(), Status::Loading);
        assert_eq!(heard(&source), "old");
        // Another selection never shows the songs of this one, and finds its own again.
        page.change(|mut inside| inside.id.set("a".into()));
        assert!(!page.shows_something());
        page.change(|mut inside| inside.id.set("old".into()));
        assert!(page.shows_something());
        assert_eq!(heard(&source), "a old");
    }
}

#[test]
fn what_is_remembered_stays_if_the_source_fails() {
    let source = Echo::default();
    source.old.set(Some(Old::AtOnce));
    let mut page = Page::open(&source, "gone");
    assert!(!page.shows_something());
    assert_eq!(page.status(), Status::Failed(SourceError::Denied));
    source.broken.set(true);
    let mut page = Page::open(&source, "old");
    assert!(page.shows_something());
    assert_eq!(page.status(), Status::Failed(SourceError::Offline));
}
