//! Stats: saved rankings, their comparison and genre shares.

mod compare;
mod screen;

pub use screen::{StatsScreen, StatsState};

pub const STYLE: &str = include_str!("../style.css");
