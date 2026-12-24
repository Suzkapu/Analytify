//! Types and rules shared by every feature.
//!
//! This crate knows nothing about Dioxus, browsers or a specific provider.

mod copy;
mod date;
mod music;
mod ranking;
mod source;

pub use copy::{COPY_STEP, CopyProblem, NewPlaylist, Obstacle, PlaylistCopy};
pub use date::{Date, Moment};
pub use music::{
    Album, Art, Artist, ArtistRef, Coverage, CoverageResult, Owner, Play, PlayLog, PlayTime,
    Playlist, PlaylistSong, Track, UNVERIFIED, is_verified, isrc, matches,
};
pub use ranking::{Basis, Completeness, Movement, Period, Ranked, Ranking, climbers, movements};
pub use source::{
    Account, Capabilities, MusicSource, Pending, Retention, Source, SourceError, SourceId,
    StorageRules, ready,
};
