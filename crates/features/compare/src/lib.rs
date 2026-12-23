//! Comparing playlists, alone or with a group where nobody sees the others' choices.

mod combine;
mod group_screen;
mod pick;
mod room;
mod screen;
mod venn;

pub use combine::{Combined, Entry, Region, combine};
pub use room::{Member, MemberState, Mode, Room};
pub use screen::{CompareScreen, CompareState};

pub const STYLE: &str = include_str!("../style.css");
