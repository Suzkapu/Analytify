//! What a source was asked and what it answered, so that the answers can outlive a request, and on a
//! device also the app.

use crate::{Artist, Period, PlayLog, Playlist, PlaylistSong, Ranking, Track};
use std::{future::Future, pin::Pin};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Question {
    TopSongs(Period),
    TopArtists(Period),
    Plays,
    Playlists,
    /// The songs of the playlist with this ID.
    Content(String),
    Artist(String),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Answer {
    TopSongs(Ranking<Track>),
    TopArtists(Ranking<Artist>),
    Plays(PlayLog),
    Playlists(Vec<Playlist>),
    Content(Content),
    /// `None` if the source does not know this artist.
    Artist(Option<Artist>),
}

/// The songs of a playlist and what is needed to find out later whether they are still the same.
#[derive(Clone, PartialEq, Debug)]
pub struct Content {
    /// See [`Playlist::mark`]. Never newer than the songs.
    pub mark: Option<String>,
    /// When the whole list was read, in milliseconds since 1970.
    pub read: f64,
    pub songs: Vec<PlaylistSong>,
}

/// What happened to a playlist since someone read it. Whatever has a mark is up to date with it.
#[derive(Clone, PartialEq, Debug)]
pub enum Since {
    Same,
    /// Only new songs. This is the whole list with them.
    Grown(Option<String>, Vec<PlaylistSong>),
    /// It has to be read again.
    Changed(Option<String>),
}

/// For every question the time and the answer, if there is one.
pub type Finding = Pin<Box<dyn Future<Output = Vec<Option<(f64, Answer)>>>>>;
pub type Putting = Pin<Box<dyn Future<Output = ()>>>;

/// Keeps the last answer to every question between two starts of the app. It belongs to one account.
/// Nobody depends on it, so a shelf that can't keep something just forgets it.
pub trait Shelf {
    fn find(&self, questions: Vec<Question>) -> Finding;
    /// The time is in milliseconds since 1970. A new list of playlists ends the songs of all the
    /// playlists that are not in it.
    fn put(&self, answers: Vec<(Question, f64, Answer)>) -> Putting;
    fn forget(&self, question: Question) -> Putting;
}
