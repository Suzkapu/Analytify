//! Copying a playlist when everything works, and when answers get lost on the way.

use analytify_core::{
    Album, Art, Artist, Capabilities, CopyProblem, Date, MusicSource, NewPlaylist, Obstacle,
    Pending, Period, PlayLog, Playlist, PlaylistCopy, PlaylistSong, Ranking, Source, SourceError,
    Track, ready,
};
use std::{
    cell::RefCell,
    future::Future,
    rc::Rc,
    task::{Context, Poll, Waker},
};

/// What goes wrong with one request.
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    /// Nothing happened.
    Refused(SourceError),
    /// It worked, but the answer never came.
    AnswerLost,
}

#[derive(Default)]
struct Service {
    /// The songs of each playlist that was created.
    playlists: Vec<(String, Vec<String>)>,
    /// The size of each delivery.
    deliveries: Vec<usize>,
    /// Counts down the requests until something goes wrong.
    fault: Option<(usize, Fault)>,
}

impl Service {
    fn request<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> Result<T, SourceError> {
        let now = match &mut self.fault {
            Some((0, _)) => self.fault.take(),
            Some((left, _)) => {
                *left -= 1;
                None
            }
            None => None,
        };
        match now {
            Some((_, Fault::Refused(error))) => Err(error),
            Some((_, Fault::AnswerLost)) => {
                work(self);
                Err(SourceError::Offline)
            }
            None => Ok(work(self)),
        }
    }
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Service>>);

impl MusicSource for Fake {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }
    fn today(&self) -> Date {
        Date::new(2026, 5, 14)
    }
    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        Vec::new()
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
    fn playlist_songs(&self, _: &str) -> Pending<Vec<PlaylistSong>> {
        ready(Err(SourceError::Unsupported))
    }
    fn obstacle(&self, song: &Track) -> Option<Obstacle> {
        song.id.starts_with("file").then_some(Obstacle::LocalFile)
    }
    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        ready(self.0.borrow_mut().request(|service| {
            service.playlists.push((name.into(), Vec::new()));
            NewPlaylist {
                id: (service.playlists.len() - 1).to_string(),
                url: None,
            }
        }))
    }
    fn add_to_playlist(&self, id: &str, songs: &[Rc<Track>]) -> Pending<()> {
        ready(self.0.borrow_mut().request(|service| {
            service.deliveries.push(songs.len());
            assert!(service.deliveries.len() < 100, "the copy never ends");
            let list = &mut service.playlists[id.parse::<usize>().unwrap()].1;
            list.extend(songs.iter().map(|song| song.id.clone()));
        }))
    }
    fn playlist_length(&self, id: &str) -> Pending<usize> {
        let at: usize = id.parse().unwrap();
        ready(
            self.0
                .borrow_mut()
                .request(|service| service.playlists[at].1.len()),
        )
    }
}

fn song(id: &str) -> Rc<Track> {
    Rc::new(Track {
        id: id.into(),
        title: id.into(),
        artists: Vec::new(),
        album: Rc::new(Album {
            id: String::new(),
            title: String::new(),
            artist: String::new(),
            released: None,
            total: None,
            art: Art::default(),
            url: None,
        }),
        seconds: 100,
        explicit: false,
        url: None,
        isrc: None,
    })
}

fn songs(count: usize) -> Vec<Rc<Track>> {
    (0..count).map(|n| song(&format!("s{n}"))).collect()
}

fn wait<T>(work: impl Future<Output = T>) -> T {
    let mut context = Context::from_waker(Waker::noop());
    match std::pin::pin!(work).poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("nothing waits here"),
    }
}

/// A copy of 250 songs for which the request with this number goes wrong.
fn start(fault: Option<(usize, Fault)>) -> (Fake, Source, PlaylistCopy) {
    let fake = Fake::default();
    fake.0.borrow_mut().fault = fault;
    let source = Source::new(fake.clone());
    let copy = PlaylistCopy::new(&source, "  Mix ", &songs(250));
    (fake, source, copy)
}

fn complete(fake: &Fake) {
    let service = fake.0.borrow();
    let expected: Vec<_> = songs(250).iter().map(|song| song.id.clone()).collect();
    assert_eq!(service.playlists, [("Mix".to_string(), expected)]);
}

#[test]
fn a_long_playlist_arrives_complete_and_in_order() {
    let (fake, source, mut copy) = start(None);
    assert!(!copy.is_started());
    let mut heard = Vec::new();
    let made = wait(copy.run(&source, |done| heard.push(done))).unwrap();
    assert_eq!(made.id, "0");
    assert_eq!(heard, [0, 100, 200, 250]);
    assert_eq!(fake.0.borrow().deliveries, [100, 100, 50]);
    complete(&fake);
}

#[test]
fn songs_that_cannot_be_copied_stay_out() {
    let source = Source::new(Fake::default());
    let mixed = [song("a"), song("file"), song("b")];
    let copy = PlaylistCopy::new(&source, "Mix", &mixed);
    assert_eq!((copy.len(), copy.is_empty()), (2, false));
    let nothing = PlaylistCopy::new(&source, "Mix", &mixed[1..2]);
    assert!(nothing.is_empty());
}

#[test]
fn a_lost_answer_to_creating_never_leads_to_a_second_playlist_by_itself() {
    let (fake, source, mut copy) = start(Some((0, Fault::AnswerLost)));
    assert_eq!(wait(copy.run(&source, |_| {})), Err(CopyProblem::Unclear));
    assert_eq!(fake.0.borrow().playlists.len(), 1);
    assert!(!copy.is_started());
    // A server that fails while answering may have created it as well.
    let failed = Fault::Refused(SourceError::Failed);
    let (_, source, mut copy) = start(Some((0, failed)));
    assert_eq!(wait(copy.run(&source, |_| {})), Err(CopyProblem::Unclear));
}

#[test]
fn an_unreadable_answer_to_creating_may_hide_a_new_playlist() {
    let unreadable = Fault::Refused(SourceError::Unreadable);
    let (_, source, mut copy) = start(Some((0, unreadable)));
    assert_eq!(wait(copy.run(&source, |_| {})), Err(CopyProblem::Unclear));
    assert!(!copy.is_started());
}

#[test]
fn a_refusal_leaves_nothing_behind_and_can_be_repeated() {
    let refused = Fault::Refused(SourceError::Permission);
    let (fake, source, mut copy) = start(Some((0, refused)));
    let answer = wait(copy.run(&source, |_| {}));
    assert_eq!(answer, Err(CopyProblem::Source(SourceError::Permission)));
    assert!(fake.0.borrow().playlists.is_empty());
    assert!(wait(copy.run(&source, |_| {})).is_ok());
    complete(&fake);
}

#[test]
fn an_interrupted_copy_continues_in_the_same_playlist() {
    for fault in [Fault::AnswerLost, Fault::Refused(SourceError::Offline)] {
        // The second delivery goes wrong.
        let (fake, source, mut copy) = start(Some((2, fault)));
        let answer = wait(copy.run(&source, |_| {}));
        assert_eq!(answer, Err(CopyProblem::Source(SourceError::Offline)));
        assert!(copy.is_started());
        let arrived = if fault == Fault::AnswerLost { 200 } else { 100 };
        let mut heard = Vec::new();
        wait(copy.run(&source, |done| heard.push(done))).unwrap();
        assert_eq!(heard[0], arrived);
        complete(&fake);
    }
}
