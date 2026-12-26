//! What was loaded once shows again at once, and only what changed is loaded.

use analytify_core::{
    Album, Answer, Arrived, Art, Artist, Capabilities, Content, Date, Finding, MusicSource, Owner,
    Pending, Period, PlayLog, Playlist, PlaylistSong, Putting, Question, Ranking, RecentSource,
    Shelf, Since, Source, SourceError, Track, ready,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    task::{Context, Poll, Waker},
};

thread_local! { static NOW: Cell<f64> = const { Cell::new(0.0) }; }

const MINUTE: f64 = 60_000.0;
const DAY: f64 = 24.0 * 60.0 * MINUTE;

fn later(time: f64) {
    NOW.set(NOW.get() + time);
}

fn song(id: &str) -> PlaylistSong {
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
        id: id.into(),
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

/// A source with playlists that the test changes. It writes down what it is asked.
#[derive(Clone, Default)]
struct Live {
    asked: Rc<RefCell<Vec<String>>>,
    /// The mark and the songs of every playlist.
    lists: Rc<RefCell<Vec<(String, String, String)>>>,
    /// Whether the source can tell the new songs from the old ones.
    grown: Rc<Cell<bool>>,
    problem: Rc<Cell<Option<SourceError>>>,
}

impl Live {
    fn set(&self, id: &str, mark: &str, songs: &str) {
        let mut lists = self.lists.borrow_mut();
        lists.retain(|(known, ..)| known != id);
        lists.push((id.into(), mark.into(), songs.into()));
    }

    fn hear<T: 'static>(&self, what: String, answer: T) -> Pending<T> {
        self.asked.borrow_mut().push(what);
        ready(self.problem.get().map_or(Ok(answer), Err))
    }

    fn find(&self, id: &str) -> (String, Vec<PlaylistSong>) {
        let lists = self.lists.borrow();
        let (_, mark, songs) = lists.iter().find(|(known, ..)| known == id).unwrap();
        (mark.clone(), songs.split(' ').map(song).collect())
    }

    fn heard(&self) -> String {
        self.asked.take().join(", ")
    }
}

impl MusicSource for Live {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }
    fn today(&self) -> Date {
        Date::new(2026, 5, 14)
    }
    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        vec![self.today()]
    }
    fn top_songs(&self, _: Period, _: Date) -> Pending<Ranking<Track>> {
        ready(Err(SourceError::Unsupported))
    }
    fn top_artists(&self, _: Period, _: Date) -> Pending<Ranking<Artist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn plays(&self) -> Pending<PlayLog> {
        self.hear(
            "plays".into(),
            PlayLog::new(vec![], vec![], analytify_core::Moment::from_utc(0, 0)),
        )
    }
    fn playlists(&self) -> Pending<Vec<Playlist>> {
        let list = |(id, mark, _): &(String, String, String)| Playlist {
            id: id.clone(),
            name: id.clone(),
            owner: Owner::Me,
            count: None,
            favourites: false,
            art: Art::default(),
            url: None,
            mark: Some(mark.clone()),
        };
        let lists = self.lists.borrow().iter().map(list).collect();
        self.hear("lists".into(), lists)
    }
    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        let songs = self.find(id).1;
        self.hear(format!("all of {id}"), songs)
    }
    fn playlist_songs_arriving(&self, id: &str, _: Arrived) -> Pending<Vec<PlaylistSong>> {
        self.playlist_songs(id)
    }
    fn playlist_since(&self, id: &str, known: &Content, mark: Option<String>) -> Pending<Since> {
        let (now, songs) = self.find(id);
        let since = if known.mark.as_ref() == Some(&now) {
            assert_eq!(mark, None, "the marks are the same, nobody has to ask");
            Since::Same
        } else if self.grown.get() {
            Since::Grown(Some(now), songs)
        } else {
            Since::Changed(Some(now))
        };
        self.hear(format!("news of {id}"), since)
    }
    fn add_to_playlist(&self, _: &str, _: &[Rc<Track>]) -> Pending<()> {
        self.hear("add".into(), ())
    }
}

/// A device that keeps everything between two starts of the app.
#[derive(Clone, Default)]
struct Device(Rc<RefCell<HashMap<Question, (f64, Answer)>>>);

impl Shelf for Device {
    fn find(&self, questions: Vec<Question>) -> Finding {
        let kept = self.0.borrow();
        let found = questions.iter().map(|q| kept.get(q).cloned()).collect();
        Box::pin(std::future::ready(found))
    }
    fn put(&self, answers: Vec<(Question, f64, Answer)>) -> Putting {
        let mut kept = self.0.borrow_mut();
        for (question, at, answer) in answers {
            if let Answer::Playlists(lists) = &answer {
                kept.retain(|question, _| match question {
                    Question::Content(id) => lists.iter().any(|list| list.id == *id),
                    _ => true,
                });
            }
            kept.insert(question, (at, answer));
        }
        Box::pin(std::future::ready(()))
    }
    fn forget(&self, question: Question) -> Putting {
        self.0.borrow_mut().remove(&question);
        Box::pin(std::future::ready(()))
    }
}

fn wait<T>(mut pending: Pending<T>) -> Result<T, SourceError> {
    match pending
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("nothing waits here"),
    }
}

fn ids(songs: Result<Vec<PlaylistSong>, SourceError>) -> String {
    let songs = songs.unwrap();
    let ids: Vec<_> = songs.iter().map(|s| s.track.id.as_str()).collect();
    ids.join(" ")
}

fn open(live: &Live, device: &Device) -> RecentSource {
    let shelf = Rc::new(device.clone());
    RecentSource::new(Source::new(live.clone()), || NOW.get(), Some(shelf))
}

fn start() -> (Live, Device, RecentSource) {
    NOW.set(1.8e12);
    let (live, device) = (Live::default(), Device::default());
    live.set("mix", "v1", "a b");
    let source = open(&live, &device);
    (live, device, source)
}

/// Reads the playlist like someone who opens the list of playlists first.
fn visit(source: &RecentSource) -> String {
    wait(source.playlists()).unwrap();
    ids(wait(source.playlist_songs("mix")))
}

#[test]
fn a_playlist_that_did_not_change_is_never_loaded_again() {
    let (live, _, source) = start();
    assert_eq!(visit(&source), "a b");
    assert_eq!(live.heard(), "lists, all of mix");
    later(6.0 * MINUTE);
    // The list of playlists already says that nothing changed.
    assert_eq!(visit(&source), "a b");
    assert_eq!(live.heard(), "lists");
    later(6.0 * MINUTE);
    // Without a new list one short question is enough.
    assert_eq!(ids(wait(source.playlist_songs("mix"))), "a b");
    assert_eq!(live.heard(), "news of mix");
    // That counts as an answer for the next minutes.
    assert_eq!(ids(wait(source.playlist_songs("mix"))), "a b");
    assert_eq!(live.heard(), "");
}

#[test]
fn a_playlist_that_changed_is_loaded_again() {
    let (live, _, source) = start();
    visit(&source);
    live.set("mix", "v2", "b c");
    later(6.0 * MINUTE);
    assert_eq!(visit(&source), "b c");
    assert_eq!(
        live.heard(),
        "lists, all of mix, lists, news of mix, all of mix"
    );
    live.set("mix", "v3", "c");
    later(6.0 * MINUTE);
    assert_eq!(ids(wait(source.playlist_songs("mix"))), "c");
    assert_eq!(live.heard(), "news of mix, all of mix");
    later(6.0 * MINUTE);
    assert_eq!(ids(wait(source.playlist_songs("mix"))), "c");
    assert_eq!(live.heard(), "news of mix");
}

#[test]
fn only_the_new_songs_are_loaded_if_the_source_knows_them() {
    let (live, device, source) = start();
    visit(&source);
    live.grown.set(true);
    live.set("mix", "v2", "n a b");
    later(6.0 * MINUTE);
    assert_eq!(ids(wait(source.playlist_songs("mix"))), "n a b");
    assert_eq!(live.heard(), "lists, all of mix, news of mix");
    // The next time nothing is new, and the device knows the new song as well.
    later(6.0 * MINUTE);
    assert_eq!(visit(&source), "n a b");
    assert_eq!(live.heard(), "lists");
    let again = open(&live, &device);
    assert_eq!(ids(wait(again.playlist_songs("mix"))), "n a b");
    assert_eq!(live.heard(), "news of mix");
}

/// Songs can get another name or cover without any change to the playlist.
#[test]
fn everything_is_read_again_after_a_week() {
    let (live, _, source) = start();
    visit(&source);
    for _ in 0..6 {
        later(DAY);
        visit(&source);
    }
    assert_eq!(live.heard().matches("all of mix").count(), 1);
    later(DAY);
    visit(&source);
    assert_eq!(live.heard(), "lists, all of mix");
}

#[test]
fn a_refresh_asks_what_changed_and_loads_nothing_twice() {
    let (live, device, source) = start();
    visit(&source);
    live.heard();
    source.refresh();
    assert_eq!(ids(wait(source.playlist_songs("mix"))), "a b");
    assert_eq!(live.heard(), "news of mix");
    // What the device kept from before the refresh is not new either.
    let again = open(&live, &device);
    again.refresh();
    assert_eq!(ids(wait(again.playlist_songs("mix"))), "a b");
    assert_eq!(live.heard(), "news of mix");
}

#[test]
fn songs_that_were_just_added_never_hide_behind_an_old_mark() {
    let (live, _, source) = start();
    visit(&source);
    live.heard();
    live.set("mix", "v1", "a b c");
    wait(source.add_to_playlist("mix", &[])).unwrap();
    assert_eq!(ids(wait(source.playlist_songs("mix"))), "a b c");
    assert_eq!(live.heard(), "add, all of mix");
}

#[test]
fn the_last_answer_is_there_after_a_restart() {
    let (live, device, source) = start();
    visit(&source);
    wait(source.plays()).unwrap();
    live.heard();
    later(30.0 * DAY);
    let source = open(&live, &device);
    let known = source.remembered().expect("something is remembered");
    assert_eq!(wait(known.playlists()).unwrap().len(), 1);
    assert_eq!(ids(wait(known.playlist_songs("mix"))), "a b");
    assert!(wait(known.plays()).is_ok());
    // Looking at it costs nothing, and what is unknown is no answer.
    assert!(wait(known.playlist_songs("other")).is_err());
    assert!(wait(known.top_songs(Period::OneYear, known.today())).is_err());
    assert_eq!(live.heard(), "");
    // The real answer is still asked for.
    wait(source.playlists()).unwrap();
    assert_eq!(live.heard(), "lists");
}

#[test]
fn a_restart_within_a_few_minutes_asks_nothing() {
    let (live, device, source) = start();
    visit(&source);
    live.heard();
    later(MINUTE);
    assert_eq!(visit(&open(&live, &device)), "a b");
    assert_eq!(live.heard(), "");
}

#[test]
fn without_a_connection_the_last_answer_stays() {
    let (live, _, source) = start();
    visit(&source);
    later(6.0 * MINUTE);
    live.heard();
    live.problem.set(Some(SourceError::Offline));
    let answer = wait(source.playlist_songs("mix"));
    assert_eq!(answer.unwrap_err(), SourceError::Offline);
    // Nobody tries the whole list if not even the short question got through.
    assert_eq!(live.heard(), "news of mix");
    let known = source.remembered().unwrap();
    assert_eq!(ids(wait(known.playlist_songs("mix"))), "a b");
}

#[test]
fn a_playlist_that_is_gone_is_forgotten() {
    let (live, _, source) = start();
    live.set("other", "v1", "x");
    visit(&source);
    wait(source.playlist_songs("other")).unwrap();
    live.lists.borrow_mut().retain(|(id, ..)| id != "mix");
    source.refresh();
    wait(source.playlists()).unwrap();
    let known = source.remembered().unwrap();
    assert_eq!(ids(wait(known.playlist_songs("other"))), "x");
    assert!(wait(known.playlist_songs("mix")).is_err());
}

#[test]
fn a_playlist_that_is_no_longer_allowed_is_forgotten() {
    let (live, _, source) = start();
    visit(&source);
    later(6.0 * MINUTE);
    live.problem.set(Some(SourceError::Denied));
    assert!(wait(source.playlist_songs("mix")).is_err());
    let known = source.remembered().unwrap();
    assert!(wait(known.playlist_songs("mix")).is_err());
}
