use crate::{
    Artist, Content, Date, NewPlaylist, Obstacle, Period, PlayLog, Playlist, PlaylistSong, Ranking,
    Since, Track,
};
use std::{future::Future, ops::Deref, pin::Pin, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SourceError {
    Offline,
    /// There was an answer, but not one that this version understands.
    Unreadable,
    /// The session ended or was revoked. Signing in again helps.
    Reconnect,
    /// The account or the app is not allowed to read this.
    Denied,
    /// Too many requests. Trying again right away makes it worse.
    Busy,
    /// The source gives nothing more for a while, often for hours. Trying again does not help.
    UsedUp,
    /// The source itself had a problem.
    Failed,
    /// The person has not allowed this yet. The provider can ask them.
    Permission,
    /// The source does not offer this at all.
    Unsupported,
}

/// Whose data a source answers with.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Account {
    pub source: SourceId,
    /// The permanent ID that the source made for linking accounts. Everything is saved under it.
    pub id: String,
    /// An older ID of the same account. Only data from the previous Analytify still carries it.
    pub former: Option<String>,
}

/// Identifies the provider within the active profile, independent of the UI handle.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SourceId {
    Sample,
    Spotify,
    /// A program that notes what other players play and sends it on.
    Scrobbler,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Retention {
    #[default]
    Denied,
    Limited(std::time::Duration),
    Unlimited,
}

/// Reading a category never implies permission to store it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StorageRules {
    pub song_rankings: Retention,
    pub artist_rankings: Retention,
    pub plays: Retention,
    pub playlists: Retention,
}

/// What a source may be used for. Screens hide everything that is switched off.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Capabilities {
    pub storage: StorageRules,
    pub history: bool,
    pub playlists: bool,
    /// New private playlists can be created.
    pub copies: bool,
    /// Rankings from earlier days exist and may be compared.
    pub saved_rankings: bool,
    /// Top artists come with their genres, and shares of them may be shown.
    pub genres: bool,
    /// Other derived numbers such as playlist analysis are allowed.
    pub analysis: bool,
    /// Friends, sharing, group comparison and administration.
    pub online: bool,
    /// Games such as the Song League. Some providers allow friends but no games with their data.
    pub games: bool,
}

pub type Pending<T> = Pin<Box<dyn Future<Output = Result<T, SourceError>>>>;

/// Wraps a value that is already there.
pub fn ready<T: 'static>(value: Result<T, SourceError>) -> Pending<T> {
    Box::pin(std::future::ready(value))
}

/// Hears everything that arrived so far, each time there is more.
pub type Arrived = Rc<dyn Fn(&[PlaylistSong])>;

/// The one boundary between the app and whoever provides the music data.
pub trait MusicSource {
    fn capabilities(&self) -> Capabilities;
    /// Who the answers belong to. Without a permanent ID there is no account, and nothing is saved.
    fn account(&self) -> Pending<Account> {
        ready(Err(SourceError::Unsupported))
    }
    fn today(&self) -> Date;
    /// The person asked for the latest data, so nothing may be answered from memory.
    fn refresh(&self) {}
    /// Answers with what is known from before, however old, and never asks anyone. A screen can show
    /// that until the new answer is there.
    fn remembered(&self) -> Option<Source> {
        None
    }
    /// Days with a complete ranking for this period, oldest first.
    fn ranking_dates(&self, period: Period) -> Vec<Date>;
    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>>;
    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>>;
    fn plays(&self) -> Pending<PlayLog>;
    fn playlists(&self) -> Pending<Vec<Playlist>>;
    fn playlist_songs(&self, id: &str) -> Pending<Vec<PlaylistSong>>;
    /// Like `playlist_songs`, for a screen that already shows the beginning of a long list. A source
    /// that answers all at once has nothing to tell before that.
    fn playlist_songs_arriving(&self, id: &str, _arrived: Arrived) -> Pending<Vec<PlaylistSong>> {
        self.playlist_songs(id)
    }
    /// Finds out with little effort what happened to a playlist since someone read it. `mark` is the
    /// present one if it is known already, and differs from the one in `known`.
    fn playlist_since(&self, _: &str, _: &Content, mark: Option<String>) -> Pending<Since> {
        ready(Ok(Since::Changed(mark)))
    }
    /// Pictures and pages of these artists, in the same order. Songs only name them. Unknown ones are
    /// left out.
    fn artists(&self, _ids: &[String]) -> Pending<Vec<Artist>> {
        ready(Err(SourceError::Unsupported))
    }

    /// Why this song cannot be put into a new playlist. `None` if it can.
    fn obstacle(&self, _song: &Track) -> Option<Obstacle> {
        None
    }
    /// Creates an empty private playlist. `Offline` means that nobody knows whether it exists now.
    fn create_playlist(&self, _name: &str) -> Pending<NewPlaylist> {
        ready(Err(SourceError::Unsupported))
    }
    /// Adds songs to the end, at most [`crate::COPY_STEP`] at once.
    fn add_to_playlist(&self, _id: &str, _songs: &[Rc<Track>]) -> Pending<()> {
        ready(Err(SourceError::Unsupported))
    }
    /// How many songs a playlist has right now.
    fn playlist_length(&self, _id: &str) -> Pending<usize> {
        ready(Err(SourceError::Unsupported))
    }
}

/// The source of the active account. Two handles are equal if they point to the same one.
#[derive(Clone)]
pub struct Source(Rc<dyn MusicSource>);

impl Source {
    pub fn new(source: impl MusicSource + 'static) -> Self {
        Self(Rc::new(source))
    }
}
impl From<Source> for Rc<dyn MusicSource> {
    fn from(source: Source) -> Self {
        source.0
    }
}
impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl Deref for Source {
    type Target = dyn MusicSource;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}
