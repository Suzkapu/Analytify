//! Stats: saved rankings, their comparison and genre shares.

mod compare;
mod genres;
mod screen;

pub use genres::{GenreShare, GenreShares, genre_shares};
pub use screen::{StatsScreen, StatsState};

pub const STYLE: &str = include_str!("../style.css");
