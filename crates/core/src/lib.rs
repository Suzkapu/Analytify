//! Types and rules shared by every feature.
//!
//! This crate knows nothing about Dioxus, browsers or a specific provider.

mod arriving;
mod copy;
mod counted;
mod date;
mod genres;
mod music;
mod ranking;
mod recall;
mod recent;
mod source;

pub use copy::{COPY_STEP, CopyProblem, NewPlaylist, Obstacle, PlaylistCopy};
pub use counted::{counted_artists, counted_songs};
pub use date::{Date, Moment};
pub use genres::{GenreShare, GenreShares, earlier_shares, genre_shares};
pub use music::{
    Album, Art, Artist, ArtistRef, Coverage, CoverageResult, Owner, Play, PlayLog, PlayTime,
    Playlist, PlaylistSong, Service, Track, UNVERIFIED, is_verified, isrc, matches,
};
pub use ranking::{Basis, Completeness, Movement, Period, Ranked, Ranking, climbers, movements};
pub use recall::{Answer, Content, Finding, Putting, Question, Shelf, Since};
pub use recent::RecentSource;
pub use source::{
    Account, Arrived, Capabilities, MusicSource, Pending, Retention, Source, SourceError, SourceId,
    StorageRules, ready,
};
