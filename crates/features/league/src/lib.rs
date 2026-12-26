//! Song League: recommend a song nobody knows yet and collect points when others keep playing it.

mod manage;
mod pick_form;
mod screen;
mod state;
mod table;

pub use analytify_rounds::*;
pub use screen::LeagueScreen;
pub use state::LeagueState;

pub const STYLE: &str = include_str!("../style.css");
