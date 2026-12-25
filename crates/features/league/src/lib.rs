//! Song League: recommend a song nobody knows yet and collect points when others keep playing it.

mod league;
mod listening;
mod manage;
mod pick_form;
mod rules;
mod screen;
mod state;
mod table;

pub use league::{JoinProblem, League, Member, Pick, Standing};
pub use listening::{Heard, Listening, Service};
pub use rules::{
    DayList, Point, Rejection, Score, check, last_scoring_day, places, points, round_start, score,
};
pub use screen::LeagueScreen;
pub use state::LeagueState;

pub const STYLE: &str = include_str!("../style.css");
