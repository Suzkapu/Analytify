//! Invented music and people for trying out Analytify without an account.
//!
//! Every name is made up. The data is always the same, so tests and reviews can rely on it.

mod catalogue;
mod listened;
mod online;
mod source;

pub use listened::listened_leagues;
pub use online::{guests, jobs, leagues, reports, social};
pub use source::{SampleSource, TODAY};
