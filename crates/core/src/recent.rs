//! Answers a few minutes old are good enough for going back and forth between pages. They only live
//! in memory, as long as the source does.

use crate::{
    Account, Arrived, Artist, Capabilities, Date, MusicSource, NewPlaylist, Obstacle, Pending,
    Period, PlayLog, Playlist, PlaylistSong, Ranking, Source, Track, arriving::Arriving, ready,
};
use std::{cell::RefCell, collections::HashMap, hash::Hash, rc::Rc};

/// How long an answer counts as recent, in milliseconds.
const RECENT: f64 = 5.0 * 60_000.0;

struct Answers<K, T>(Rc<RefCell<Held<K, T>>>);

struct Held<K, T> {
    answers: HashMap<K, (f64, T)>,
    /// Goes up when everything is forgotten, so that a late answer does not come back.
    round: u32,
}

impl<K, T> Default for Answers<K, T> {
    fn default() -> Self {
        let (answers, round) = (HashMap::new(), 0);
        Self(Rc::new(RefCell::new(Held { answers, round })))
    }
}

/// Whether something from `at` is still good enough. A clock that was set back says nothing about
/// the age.
fn is_recent(at: f64, now: f64) -> bool {
    (0.0..RECENT).contains(&(now - at))
}

impl<K: Eq + Hash + 'static, T: Clone + 'static> Answers<K, T> {
    fn get(&self, clock: fn() -> f64, key: K, load: impl FnOnce() -> Pending<T>) -> Pending<T> {
        let round = {
            let held = self.0.borrow();
            if let Some((at, answer)) = held.answers.get(&key)
                && is_recent(*at, clock())
            {
                return ready(Ok(answer.clone()));
            }
            held.round
        };
        let (held, pending) = (self.0.clone(), load());
        Box::pin(async move {
            let answer = pending.await?;
            let mut held = held.borrow_mut();
            if held.round == round {
                held.answers.insert(key, (clock(), answer.clone()));
            }
            Ok(answer)
        })
    }

    fn forget(&self) {
        let mut held = self.0.borrow_mut();
        held.answers.clear();
        held.round += 1;
    }
}

/// Lists by their ID, with the time when they were asked for.
type Underway = HashMap<String, (f64, Rc<Arriving>)>;

/// Repeats recent answers of another source instead of asking again.
pub struct RecentSource {
    live: Source,
    clock: fn() -> f64,
    songs: Answers<(Period, Date), Ranking<Track>>,
    artists: Answers<(Period, Date), Ranking<Artist>>,
    plays: Answers<(), PlayLog>,
    playlists: Answers<(), Vec<Playlist>>,
    contents: Answers<String, Vec<PlaylistSong>>,
    /// Playlists that are not complete yet, and when they were asked for.
    arriving: Rc<RefCell<Underway>>,
    /// Stay until the next refresh, because sources count every artist. `None` if nobody knows them.
    known: Rc<RefCell<HashMap<String, Option<Artist>>>>,
}

impl RecentSource {
    /// `clock` tells the milliseconds since some fixed moment.
    pub fn new(live: Source, clock: fn() -> f64) -> Self {
        Self {
            live,
            clock,
            songs: Answers::default(),
            artists: Answers::default(),
            plays: Answers::default(),
            playlists: Answers::default(),
            contents: Answers::default(),
            arriving: Rc::default(),
            known: Rc::default(),
        }
    }

    /// The playlist that someone began to load before, or a new request for it.
    fn arriving(&self, id: &str) -> Rc<Arriving> {
        let now = (self.clock)();
        let mut all = self.arriving.borrow_mut();
        if let Some((_, list)) = all.get(id).filter(|(at, _)| is_recent(*at, now)) {
            return list.clone();
        }
        let load = |arrived| self.live.playlist_songs_arriving(id, arrived);
        let list = Rc::new(Arriving::new(load));
        all.insert(id.into(), (now, list.clone()));
        list
    }
}

impl MusicSource for RecentSource {
    fn capabilities(&self) -> Capabilities {
        self.live.capabilities()
    }

    fn account(&self) -> Pending<Account> {
        self.live.account()
    }

    fn today(&self) -> Date {
        self.live.today()
    }

    fn refresh(&self) {
        self.live.refresh();
        self.songs.forget();
        self.artists.forget();
        self.plays.forget();
        self.playlists.forget();
        self.contents.forget();
        self.arriving.borrow_mut().clear();
        self.known.borrow_mut().clear();
    }

    fn ranking_dates(&self, period: Period) -> Vec<Date> {
        self.live.ranking_dates(period)
    }

    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>> {
        let load = || self.live.top_songs(period, date);
        self.songs.get(self.clock, (period, date), load)
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        let load = || self.live.top_artists(period, date);
        self.artists.get(self.clock, (period, date), load)
    }

    fn plays(&self) -> Pending<PlayLog> {
        self.plays.get(self.clock, (), || self.live.plays())
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        self.playlists.get(self.clock, (), || self.live.playlists())
    }

    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        let load = || self.live.playlist_songs(id);
        self.contents.get(self.clock, id.into(), load)
    }

    fn playlist_songs_arriving(&self, id: &str, arrived: Arrived) -> Pending<Vec<PlaylistSong>> {
        let load = || -> Pending<Vec<PlaylistSong>> {
            let list = self.arriving(id);
            let (all, id) = (self.arriving.clone(), id.to_string());
            Box::pin(async move {
                let songs = list.clone().follow(arrived).await;
                // From here on it is an answer like any other, or nothing at all.
                let mut all = all.borrow_mut();
                if all
                    .get(&id)
                    .is_some_and(|(_, held)| Rc::ptr_eq(held, &list))
                {
                    all.remove(&id);
                }
                songs
            })
        };
        self.contents.get(self.clock, id.into(), load)
    }

    fn artists(&self, ids: &[String]) -> Pending<Vec<Artist>> {
        let ids = ids.to_vec();
        let mut missing = ids.clone();
        missing.retain(|id| !self.known.borrow().contains_key(id));
        let pending = (!missing.is_empty()).then(|| self.live.artists(&missing));
        let known = self.known.clone();
        Box::pin(async move {
            if let Some(pending) = pending {
                let found = pending.await?;
                let mut known = known.borrow_mut();
                known.extend(missing.into_iter().map(|id| (id, None)));
                known.extend(found.into_iter().map(|a| (a.id.clone(), Some(a))));
            }
            let known = known.borrow();
            Ok(ids.iter().filter_map(|id| known.get(id)?.clone()).collect())
        })
    }

    fn obstacle(&self, song: &Track) -> Option<Obstacle> {
        self.live.obstacle(song)
    }

    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        self.playlists.forget();
        self.live.create_playlist(name)
    }

    fn add_to_playlist(&self, id: &str, songs: &[Rc<Track>]) -> Pending<()> {
        self.playlists.forget();
        self.contents.forget();
        self.arriving.borrow_mut().clear();
        self.live.add_to_playlist(id, songs)
    }

    fn playlist_length(&self, id: &str) -> Pending<usize> {
        self.live.playlist_length(id)
    }
}
