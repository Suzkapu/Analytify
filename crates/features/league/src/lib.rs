//! Song League: recommend a song nobody knows yet and collect points when others keep playing it.

mod manage;
mod pick_form;
mod screen;
mod state;
mod table;
mod week;

pub use analytify_rounds::*;
pub use pick_form::Candidate;
pub use screen::LeagueScreen;
pub use state::LeagueState;
pub use week::RoundOfWeek;

pub const STYLE: &str = include_str!("../style.css");
