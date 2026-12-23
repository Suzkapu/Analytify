//! Login, the one-time Spotify setup and reconnecting.

mod agreement;
mod screen;

pub use agreement::is_accepted;
pub use screen::{LoginScreen, Problem, SetupScreen};

pub const STYLE: &str = include_str!("../style.css");
