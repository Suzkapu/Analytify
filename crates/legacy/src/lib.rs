//! Turns the data of the previous Analytify into archives, which the app imports like any other.
//!
//! The old collector still runs, so this can be repeated until it is switched off. Everything about
//! the old tables stays in this crate, and it can be deleted when nobody needs it any more.

mod convert;
mod row;

pub use convert::{Problem, Report, convert};
