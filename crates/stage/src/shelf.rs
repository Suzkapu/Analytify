use analytify_core::{
    Album, Art, Artist, ArtistRef, Basis, Capabilities, Completeness, Date, Moment, MusicSource,
    NewPlaylist, Obstacle, Owner, Pending, Period, Play, PlayLog, PlayTime, Playlist, PlaylistSong,
    Ranking, SourceError, SourceId, Track,
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashMap},
    rc::Rc,
    task::{Poll, Waker},
};

/// Everything a source can offer.
pub fn everything() -> Capabilities {
    Capabilities {
        history: true,
        playlists: true,
        copies: true,
        saved_rankings: true,
        genres: true,
        analysis: true,
        online: true,
        games: true,
        ..Capabilities::default()
    }
}

/// A song that is called like its ID. It comes from the album “Album”.
pub fn song(id: &str, artists: &[&str]) -> Rc<Track> {
    let artist = |name: &&str| ArtistRef {
        id: name.to_lowercase(),
        name: name.to_string(),
    };
    Rc::new(Track {
        id: id.into(),
        title: id.into(),
        artists: artists.iter().map(artist).collect(),
        album: Rc::new(Album {
            id: "album".into(),
            title: "Album".into(),
            artist: artists.first().copied().unwrap_or_default().into(),
            released: None,
            total: None,
            art: Art::default(),
            url: None,
        }),
        seconds: 60,
        explicit: false,
        url: None,
        isrc: None,
    })
}

/// An artist whose ID is the name in small letters. Without genres the source did not answer.
pub fn artist(name: &str, genres: Option<&[&str]>) -> Rc<Artist> {
    Rc::new(Artist {
        id: name.to_lowercase(),
        name: name.into(),
        genres: genres.map(|all| all.iter().map(|genre| genre.to_string()).collect()),
        art: Art::default(),
        url: None,
    })
}

/// A complete list of the last four weeks, saved at noon.
pub fn ranking<T>(day: Date, entries: Vec<Rc<T>>) -> Ranking<T> {
    Ranking {
        period: Period::FourWeeks,
        captured: Moment::new(day, 12, 0),
        source: SourceId::Sample,
        completeness: Completeness::Complete,
        basis: Basis::Reported,
        entries,
    }
}

pub fn play(track: &Rc<Track>, at: Moment) -> Play {
    Play {
        source: SourceId::Sample,
        id: at.utc_ms.to_string(),
        track: track.clone(),
        at,
        time: PlayTime::Ended,
        heard_ms: None,
        service: None,
    }
}

/// A playlist of mine. Its ID is its name in small letters.
pub fn playlist(name: &str) -> Playlist {
    Playlist {
        id: name.to_lowercase(),
        name: name.into(),
        owner: Owner::Me,
        count: None,
        favourites: false,
        mark: None,
        art: Art::default(),
        url: None,
    }
}

/// A small library that a test fills, breaks and slows down. Clones share everything.
#[derive(Clone, Default)]
pub struct Shelf(Rc<Inside>);

struct Inside {
    can: Cell<Capabilities>,
    playlists: RefCell<Vec<Playlist>>,
    songs: RefCell<HashMap<String, Vec<PlaylistSong>>>,
    trouble: Cell<Option<SourceError>>,
    locked: RefCell<HashMap<String, SourceError>>,
    slow: Cell<bool>,
    waiting: RefCell<Vec<Waker>>,
    /// Goes up whenever the answers on their way may arrive.
    round: Cell<u32>,
    asked: RefCell<Vec<String>>,
    copies: RefCell<Vec<(String, Vec<String>)>>,
    obstacles: RefCell<HashMap<String, Obstacle>>,
    top_songs: RefCell<Vec<Ranking<Track>>>,
    top_artists: RefCell<Vec<Ranking<Artist>>>,
    plays: RefCell<Option<PlayLog>>,
}

fn find<T: Clone>(
    all: &[Ranking<T>],
    period: Period,
    day: Date,
) -> Result<Ranking<T>, SourceError> {
    let mut all = all.iter();
    let found = all.find(|r| r.period == period && r.captured.date == day);
    found.cloned().ok_or(SourceError::Unsupported)
}

/// The place of a copy, from the ID that `create_playlist` gave it.
fn number(id: &str) -> usize {
    id.parse().expect("an ID from create_playlist")
}

impl Default for Inside {
    fn default() -> Self {
        Self {
            can: Cell::new(everything()),
            playlists: RefCell::default(),
            songs: RefCell::default(),
            trouble: Cell::default(),
            locked: RefCell::default(),
            slow: Cell::default(),
            waiting: RefCell::default(),
            round: Cell::default(),
            asked: RefCell::default(),
            copies: RefCell::default(),
            obstacles: RefCell::default(),
            top_songs: RefCell::default(),
            top_artists: RefCell::default(),
            plays: RefCell::default(),
        }
    }
}

impl Shelf {
    /// Puts a playlist on the shelf, with songs that nobody dated.
    pub fn with(self, playlist: Playlist, songs: &[Rc<Track>]) -> Self {
        let undated = |track: &Rc<Track>| PlaylistSong {
            track: track.clone(),
            added: None,
        };
        self.with_dated(playlist, songs.iter().map(undated).collect())
    }

    pub fn with_dated(self, playlist: Playlist, songs: Vec<PlaylistSong>) -> Self {
        self.0.songs.borrow_mut().insert(playlist.id.clone(), songs);
        self.0.playlists.borrow_mut().push(playlist);
        self
    }

    /// Adds the top songs of one day.
    pub fn with_songs(self, songs: Ranking<Track>) -> Self {
        self.0.top_songs.borrow_mut().push(songs);
        self
    }

    /// Adds the top artists of one day.
    pub fn with_artists(self, artists: Ranking<Artist>) -> Self {
        self.0.top_artists.borrow_mut().push(artists);
        self
    }

    /// Everything that was heard. Without it nobody knows.
    pub fn with_plays(self, plays: Vec<Play>) -> Self {
        let now = Moment::new(self.today(), 12, 0);
        self.with_log(PlayLog::new(plays, Vec::new(), now))
    }

    /// The same, together with what is known about gaps.
    pub fn with_log(self, log: PlayLog) -> Self {
        self.0.plays.replace(Some(log));
        self
    }

    /// Offers less than everything.
    pub fn that_can(self, can: Capabilities) -> Self {
        self.0.can.set(can);
        self
    }

    /// This song can't be put into a new playlist.
    pub fn holds_back(self, song: &str, obstacle: Obstacle) -> Self {
        self.0.obstacles.borrow_mut().insert(song.into(), obstacle);
        self
    }

    /// From now on every question fails, or works again.
    pub fn fails(&self, error: impl Into<Option<SourceError>>) {
        self.0.trouble.set(error.into());
    }

    /// Only the songs of this playlist can't be read.
    pub fn keeps_closed(&self, id: &str, error: SourceError) {
        self.0.locked.borrow_mut().insert(id.into(), error);
    }

    /// Answers arrive only once this is over. The page then has to be looked at again.
    pub fn is_slow(&self, slow: bool) {
        self.0.slow.set(slow);
        if !slow {
            self.lets_through();
        }
    }

    /// Only the answers that are on their way arrive. The next ones are as slow as before.
    pub fn lets_through(&self) {
        self.0.round.set(self.0.round.get() + 1);
        self.0.waiting.take().into_iter().for_each(Waker::wake);
    }

    /// The questions since the last look: `playlists`, `plays`, `refresh`, the ID of a playlist, or
    /// `songs` and `artists` with a day.
    pub fn asked(&self) -> Vec<String> {
        self.0.asked.take()
    }

    /// Name and song IDs of every playlist that was created.
    pub fn copies(&self) -> Vec<(String, Vec<String>)> {
        self.0.copies.borrow().clone()
    }

    fn note(&self, question: &str) {
        self.0.asked.borrow_mut().push(question.into());
    }

    fn answer<T: Clone + Unpin + 'static>(&self, value: Result<T, SourceError>) -> Pending<T> {
        let inside = self.0.clone();
        let value = match inside.trouble.get() {
            Some(error) => Err(error),
            None => value,
        };
        let round = inside.round.get();
        Box::pin(std::future::poll_fn(move |context| {
            if inside.slow.get() && inside.round.get() == round {
                inside.waiting.borrow_mut().push(context.waker().clone());
                return Poll::Pending;
            }
            Poll::Ready(value.clone())
        }))
    }
}

impl MusicSource for Shelf {
    fn capabilities(&self) -> Capabilities {
        self.0.can.get()
    }
    /// A Thursday.
    fn today(&self) -> Date {
        Date::new(2026, 5, 14)
    }
    fn refresh(&self) {
        self.note("refresh");
    }
    fn ranking_dates(&self, period: Period) -> Vec<Date> {
        let (songs, artists) = (self.0.top_songs.borrow(), self.0.top_artists.borrow());
        let songs = songs.iter().map(|r| (r.period, r.captured.date));
        let artists = artists.iter().map(|r| (r.period, r.captured.date));
        let dates = songs.chain(artists).filter(|(of, _)| *of == period);
        let dates: BTreeSet<_> = dates.map(|(_, date)| date).collect();
        dates.into_iter().collect()
    }
    fn top_songs(&self, period: Period, day: Date) -> Pending<Ranking<Track>> {
        self.note(&format!("songs {day}"));
        self.answer(find(&self.0.top_songs.borrow(), period, day))
    }
    fn top_artists(&self, period: Period, day: Date) -> Pending<Ranking<Artist>> {
        self.note(&format!("artists {day}"));
        self.answer(find(&self.0.top_artists.borrow(), period, day))
    }
    fn plays(&self) -> Pending<PlayLog> {
        self.note("plays");
        self.answer(
            self.0
                .plays
                .borrow()
                .clone()
                .ok_or(SourceError::Unsupported),
        )
    }
    fn playlists(&self) -> Pending<Vec<Playlist>> {
        self.note("playlists");
        self.answer(Ok(self.0.playlists.borrow().clone()))
    }
    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>> {
        self.note(id);
        if let Some(error) = self.0.locked.borrow().get(id) {
            return self.answer(Err(*error));
        }
        let songs = self.0.songs.borrow().get(id).cloned();
        self.answer(songs.ok_or(SourceError::Denied))
    }
    fn obstacle(&self, song: &Track) -> Option<Obstacle> {
        self.0.obstacles.borrow().get(&song.id).copied()
    }
    fn create_playlist(&self, name: &str) -> Pending<NewPlaylist> {
        if let Some(error) = self.0.trouble.get() {
            return self.answer(Err(error));
        }
        let mut copies = self.0.copies.borrow_mut();
        copies.push((name.into(), Vec::new()));
        self.answer(Ok(NewPlaylist {
            id: (copies.len() - 1).to_string(),
            url: Some(format!("https://music.example/{name}")),
        }))
    }
    fn add_to_playlist(&self, id: &str, songs: &[Rc<Track>]) -> Pending<()> {
        if self.0.trouble.get().is_none() {
            let ids = songs.iter().map(|song| song.id.clone());
            self.0.copies.borrow_mut()[number(id)].1.extend(ids);
        }
        self.answer(Ok(()))
    }
    fn playlist_length(&self, id: &str) -> Pending<usize> {
        let length = self.0.copies.borrow()[number(id)].1.len();
        self.answer(Ok(length))
    }
}
