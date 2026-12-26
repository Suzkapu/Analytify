//! Repeats what a source answered before. An answer a few minutes old is good enough for going back
//! and forth between pages. After that the source is asked what is new, while the last answer can
//! already show, see [`MusicSource::remembered`].

use crate::{
    Account, Answer, Arrived, Artist, Capabilities, Content, Date, MusicSource, NewPlaylist,
    Obstacle, Pending, Period, PlayLog, Playlist, PlaylistSong, Question, Ranking, Shelf, Since,
    Source, SourceError, Track, arriving::Arriving, ready,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

/// How long an answer counts as recent, in milliseconds.
const RECENT: f64 = 5.0 * 60_000.0;
/// Names, covers and pictures can change without a trace, so nothing is repeated for longer.
const READ_AGAIN: f64 = 7.0 * 24.0 * 60.0 * 60_000.0;
/// The time of an answer that has to be asked for again.
const OUTDATED: f64 = f64::NEG_INFINITY;

/// Whether something from `at` is younger than `limit`. A clock that was set back says nothing about
/// the age.
fn is_younger(at: f64, now: f64, limit: f64) -> bool {
    (0.0..limit).contains(&(now - at))
}

fn is_recent(at: f64, now: f64) -> bool {
    is_younger(at, now, RECENT)
}

/// Lists by their ID, with the time when they were asked for.
type Underway = HashMap<String, (f64, Rc<Arriving>)>;

struct Memory {
    live: Source,
    clock: fn() -> f64,
    shelf: Option<Rc<dyn Shelf>>,
    answers: RefCell<HashMap<Question, (f64, Answer)>>,
    /// Playlists that are not complete yet, and when they were asked for.
    arriving: RefCell<Underway>,
    /// Goes up with every refresh, so that a late answer does not count as a new one.
    round: Cell<u32>,
    /// When the last refresh was.
    refreshed: Cell<f64>,
}

impl Memory {
    fn now(&self) -> f64 {
        (self.clock)()
    }

    /// The last answers of any age.
    async fn recall(&self, questions: &[Question]) -> Vec<Option<(f64, Answer)>> {
        let look = |question| self.answers.borrow().get(question).cloned();
        let mut found: Vec<_> = questions.iter().map(look).collect();
        let missing: Vec<_> = (0..found.len()).filter(|&i| found[i].is_none()).collect();
        let Some(shelf) = self.shelf.as_ref().filter(|_| !missing.is_empty()) else {
            return found;
        };
        let wanted = missing.iter().map(|&i| questions[i].clone()).collect();
        let kept = shelf.find(wanted).await;
        let mut answers = self.answers.borrow_mut();
        for (index, kept) in missing.into_iter().zip(kept) {
            let question = &questions[index];
            // Something newer may have arrived in the meantime.
            found[index] = answers.get(question).cloned().or_else(|| {
                let (at, answer) = kept?;
                let artist = matches!(question, Question::Artist(_));
                let old = !artist && at <= self.refreshed.get();
                let kept = (if old { OUTDATED } else { at }, answer);
                answers.insert(question.clone(), kept.clone());
                Some(kept)
            });
        }
        found
    }

    async fn recall_one(&self, question: &Question) -> Option<(f64, Answer)> {
        let found = self.recall(std::slice::from_ref(question)).await;
        found.into_iter().next().flatten()
    }

    fn hold(&self, question: Question, answer: Answer) {
        let mut answers = self.answers.borrow_mut();
        if let Answer::Playlists(lists) = &answer {
            answers.retain(|question, _| match question {
                Question::Content(id) => lists.iter().any(|list| list.id == *id),
                _ => true,
            });
        }
        answers.insert(question, (self.now(), answer));
    }

    /// Remembers answers from the source, unless someone refreshed since `round`.
    async fn keep(&self, round: u32, new: Vec<(Question, Answer)>) {
        if self.round.get() != round {
            return;
        }
        for (question, answer) in &new {
            self.hold(question.clone(), answer.clone());
        }
        if let Some(shelf) = &self.shelf {
            let at = self.now();
            // Someone who is unknown now may only be so for the moment.
            let known = |(_, answer): &(_, Answer)| *answer != Answer::Artist(None);
            let new = new.into_iter().filter(known);
            shelf.put(new.map(|(q, a)| (q, at, a)).collect()).await;
        }
    }

    async fn forget(&self, question: Question) {
        self.answers.borrow_mut().remove(&question);
        if let Some(shelf) = &self.shelf {
            shelf.forget(question).await;
        }
    }

    /// The next one who wants to know has to ask the source.
    fn outdate(&self, question: &Question) {
        if let Some((at, _)) = self.answers.borrow_mut().get_mut(question) {
            *at = OUTDATED;
        }
    }

    /// The mark in the list of playlists, if that is recent.
    fn mark(&self, id: &str) -> Option<String> {
        match self.answers.borrow().get(&Question::Playlists) {
            Some((at, Answer::Playlists(lists))) if is_recent(*at, self.now()) => {
                lists.iter().find(|list| list.id == id)?.mark.clone()
            }
            _ => None,
        }
    }

    async fn since(&self, id: &str, known: &Content) -> Result<Since, SourceError> {
        let mark = self.mark(id);
        if !is_younger(known.read, self.now(), READ_AGAIN) {
            return Ok(Since::Changed(mark));
        }
        if mark.is_some() && mark == known.mark {
            return Ok(Since::Same);
        }
        self.live.playlist_since(id, known, mark).await
    }

    /// The songs of a playlist. Only what the last answer does not know yet is loaded.
    async fn read(&self, id: String, arrived: Arrived) -> Result<Vec<PlaylistSong>, SourceError> {
        let (round, question) = (self.round.get(), Question::Content(id.clone()));
        let known = match self.recall_one(&question).await {
            Some((_, Answer::Content(known))) => Some(known),
            _ => None,
        };
        let since = match &known {
            Some(known) => match self.since(&id, known).await {
                // The whole list may have a better answer.
                Err(SourceError::Denied | SourceError::Unreadable | SourceError::Unsupported) => {
                    Since::Changed(None)
                }
                since => since?,
            },
            None => Since::Changed(self.mark(&id)),
        };
        let content = match (since, known) {
            (Since::Same, Some(known)) => {
                // The device has the same songs already, only the time is new.
                if self.round.get() == round {
                    self.hold(question, Answer::Content(known.clone()));
                }
                return Ok(known.songs);
            }
            (Since::Grown(mark, songs), Some(Content { read, .. })) => {
                Content { mark, read, songs }
            }
            (Since::Same | Since::Grown(..), None) => return Err(SourceError::Unreadable),
            (Since::Changed(mark), _) => {
                let read = self.now();
                let songs = self.live.playlist_songs_arriving(&id, arrived).await;
                if songs == Err(SourceError::Denied) {
                    self.forget(question.clone()).await;
                }
                let songs = songs?;
                Content { mark, read, songs }
            }
        };
        let songs = content.songs.clone();
        let new = vec![(question, Answer::Content(content))];
        self.keep(round, new).await;
        Ok(songs)
    }
}

/// Repeats recent answers of another source instead of asking again.
pub struct RecentSource(Rc<Memory>);

impl RecentSource {
    /// `clock` tells the milliseconds since 1970.
    /// With a `shelf` it also remembers what that kept from earlier starts of the app.
    pub fn new(live: Source, clock: fn() -> f64, shelf: Option<Rc<dyn Shelf>>) -> Self {
        Self(Rc::new(Memory {
            live,
            clock,
            shelf,
            answers: RefCell::default(),
            arriving: RefCell::default(),
            round: Cell::new(0),
            refreshed: Cell::new(OUTDATED),
        }))
    }

    /// The answer from memory if it is recent, or a new one.
    fn ask<T: Clone + 'static>(
        &self,
        question: Question,
        load: impl FnOnce(&Source) -> Pending<T> + 'static,
        wrap: fn(T) -> Answer,
        unwrap: fn(Answer) -> Option<T>,
    ) -> Pending<T> {
        let (memory, round) = (self.0.clone(), self.0.round.get());
        Box::pin(async move {
            if let Some((at, answer)) = memory.recall_one(&question).await
                && is_recent(at, memory.now())
                && let Some(answer) = unwrap(answer)
            {
                return Ok(answer);
            }
            let answer = load(&memory.live).await?;
            let new = vec![(question, wrap(answer.clone()))];
            memory.keep(round, new).await;
            Ok(answer)
        })
    }

    /// The playlist that someone began to load before, or a new request for it.
    fn arriving(memory: &Rc<Memory>, id: &str) -> Rc<Arriving> {
        let now = memory.now();
        let mut all = memory.arriving.borrow_mut();
        if let Some((_, list)) = all.get(id).filter(|(at, _)| is_recent(*at, now)) {
            return list.clone();
        }
        let reading = memory.clone();
        let playlist = id.to_string();
        let load = |arrived| -> Pending<Vec<PlaylistSong>> {
            Box::pin(async move { reading.read(playlist, arrived).await })
        };
        let list = Rc::new(Arriving::new(load));
        all.insert(id.into(), (now, list.clone()));
        list
    }
}

/// The variant of an answer that belongs to a question.
macro_rules! only {
    ($kind:ident) => {
        |answer| match answer {
            Answer::$kind(value) => Some(value),
            _ => None,
        }
    };
}

impl MusicSource for RecentSource {
    fn capabilities(&self) -> Capabilities {
        self.0.live.capabilities()
    }

    fn account(&self) -> Pending<Account> {
        self.0.live.account()
    }

    fn today(&self) -> Date {
        self.0.live.today()
    }

    /// Everything stays known, but the source is asked again what is new.
    fn refresh(&self) {
        let memory = &self.0;
        memory.live.refresh();
        memory.round.set(memory.round.get() + 1);
        memory.refreshed.set(memory.now());
        memory.arriving.borrow_mut().clear();
        for (at, answer) in memory.answers.borrow_mut().values_mut() {
            // Sources count every artist, and pictures hardly ever change.
            if !matches!(answer, Answer::Artist(Some(_))) {
                *at = OUTDATED;
            }
        }
    }

    fn remembered(&self) -> Option<Source> {
        Some(Source::new(Remembered(self.0.clone())))
    }

    fn ranking_dates(&self, period: Period) -> Vec<Date> {
        self.0.live.ranking_dates(period)
    }

    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>> {
        if date != self.today() {
            return self.0.live.top_songs(period, date);
        }
        let load = move |live: &Source| live.top_songs(period, date);
        let question = Question::TopSongs(period);
        self.ask(question, load, Answer::TopSongs, only!(TopSongs))
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        if date != self.today() {
            return self.0.live.top_artists(period, date);
        }
        let load = move |live: &Source| live.top_artists(period, date);
        let question = Question::TopArtists(period);
        self.ask(question, load, Answer::TopArtists, only!(TopArtists))
    }

    fn plays(&self) -> Pending<PlayLog> {
        let load = |live: &Source| live.plays();
        self.ask(Question::Plays, load, Answer::Plays, only!(Plays))
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        let load = |live: &Source| live.playlists();
        let question = Question::Playlists;
        self.ask(question, load, Answer::Playlists, only!(Playlists))
    }

    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        self.playlist_songs_arriving(id, Rc::new(|_| ()))
    }

    fn playlist_songs_arriving(&self, id: &str, arrived: Arrived) -> Pending<Vec<PlaylistSong>> {
        let (memory, id) = (self.0.clone(), id.to_string());
        Box::pin(async move {
            let known = memory.recall_one(&Question::Content(id.clone())).await;
            if let Some((at, Answer::Content(known))) = known
                && is_recent(at, memory.now())
            {
                return Ok(known.songs);
            }
            let list = Self::arriving(&memory, &id);
            let songs = list.clone().follow(arrived).await;
            // From here on it is an answer like any other, or nothing at all.
            let mut all = memory.arriving.borrow_mut();
            if all
                .get(&id)
                .is_some_and(|(_, held)| Rc::ptr_eq(held, &list))
            {
                all.remove(&id);
            }
            songs
        })
    }

    fn artists(&self, ids: &[String]) -> Pending<Vec<Artist>> {
        let (memory, ids) = (self.0.clone(), ids.to_vec());
        Box::pin(async move {
            let questions: Vec<_> = ids.iter().cloned().map(Question::Artist).collect();
            let known = memory.recall(&questions).await;
            let now = memory.now();
            let mut artists: HashMap<String, Option<Artist>> = HashMap::new();
            for (id, known) in ids.iter().zip(known) {
                if let Some((at, Answer::Artist(artist))) = known
                    && is_younger(at, now, READ_AGAIN)
                {
                    artists.insert(id.clone(), artist);
                }
            }
            let mut missing = ids.clone();
            missing.retain(|id| !artists.contains_key(id));
            if !missing.is_empty() {
                let found = memory.live.artists(&missing).await?;
                let mut new: HashMap<_, _> = missing.into_iter().map(|id| (id, None)).collect();
                new.extend(found.into_iter().map(|a| (a.id.clone(), Some(a))));
                artists.extend(new.clone());
                let new = new.into_iter();
                let new = new.map(|(id, a)| (Question::Artist(id), Answer::Artist(a)));
                // No refresh makes these old.
                memory.keep(memory.round.get(), new.collect()).await;
            }
            let found = ids.iter().filter_map(|id| artists.get(id)?.clone());
            Ok(found.collect())
        })
    }

    fn obstacle(&self, song: &Track) -> Option<Obstacle> {
        self.0.live.obstacle(song)
    }

    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        self.0.outdate(&Question::Playlists);
        self.0.live.create_playlist(name)
    }

    fn add_to_playlist(&self, id: &str, songs: &[Rc<Track>]) -> Pending<()> {
        let question = Question::Content(id.into());
        self.0.outdate(&Question::Playlists);
        self.0.arriving.borrow_mut().remove(id);
        let (memory, adding) = (self.0.clone(), self.0.live.add_to_playlist(id, songs));
        Box::pin(async move {
            // The source may repeat the old mark for a moment.
            memory.forget(question).await;
            adding.await
        })
    }

    fn playlist_length(&self, id: &str) -> Pending<usize> {
        self.0.live.playlist_length(id)
    }
}

/// Answers of any age, without ever asking the source.
struct Remembered(Rc<Memory>);

impl Remembered {
    fn recall<T: 'static>(
        &self,
        question: Question,
        unwrap: fn(Answer) -> Option<T>,
    ) -> Pending<T> {
        let memory = self.0.clone();
        Box::pin(async move {
            let known = memory.recall_one(&question).await;
            let known = known.and_then(|(_, answer)| unwrap(answer));
            known.ok_or(SourceError::Unsupported)
        })
    }
}

impl MusicSource for Remembered {
    fn capabilities(&self) -> Capabilities {
        self.0.live.capabilities()
    }

    fn today(&self) -> Date {
        self.0.live.today()
    }

    fn ranking_dates(&self, period: Period) -> Vec<Date> {
        self.0.live.ranking_dates(period)
    }

    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>> {
        if date != self.today() {
            return ready(Err(SourceError::Unsupported));
        }
        self.recall(Question::TopSongs(period), only!(TopSongs))
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        if date != self.today() {
            return ready(Err(SourceError::Unsupported));
        }
        self.recall(Question::TopArtists(period), only!(TopArtists))
    }

    fn plays(&self) -> Pending<PlayLog> {
        self.recall(Question::Plays, only!(Plays))
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        self.recall(Question::Playlists, only!(Playlists))
    }

    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        let content = self.recall(Question::Content(id.into()), only!(Content));
        Box::pin(async move { Ok(content.await?.songs) })
    }
}
