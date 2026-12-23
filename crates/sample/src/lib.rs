//! Invented music and people for trying out Analytify without an account.
//!
//! Every name is made up. The data is always the same, so tests and reviews can rely on it.

mod catalogue;
mod online;
mod source;

pub use online::{guests, jobs, leagues, reports, social};
pub use source::{SampleSource, TODAY};
