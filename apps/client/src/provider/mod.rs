//! The only place that knows the Spotify part. Without the `spotify` feature the app is built from
//! `none.rs` and does not contain the crate at all. To remove Spotify for good, delete
//! `spotify.rs`, the feature and `crates/spotify`, and nothing else has to change.

#[cfg(not(feature = "spotify"))]
#[path = "none.rs"]
mod part;
#[cfg(feature = "spotify")]
#[path = "spotify.rs"]
mod part;

pub use part::*;
