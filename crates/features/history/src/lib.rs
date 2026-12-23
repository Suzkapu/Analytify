//! History: single plays by day, with gaps and counts.

mod days;
mod screen;

pub use days::{Day, days};
pub use screen::{HistoryScreen, HistoryState};

pub const STYLE: &str = include_str!("../style.css");
