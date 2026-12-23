//! Types and rules shared by every feature.
//!
//! This crate knows nothing about Dioxus, browsers or a specific provider.

mod date;
mod music;
mod ranking;
mod source;

pub use date::{Date, Moment};
pub use music::{
    Album, Art, Artist, ArtistRef, Owner, Play, PlayLog, Playlist, PlaylistSong, Track, matches,
};
pub use ranking::{Movement, Period, Ranked, Ranking, climbers, movements};
pub use source::{Capabilities, MusicSource, Pending, Source, SourceError, ready};
