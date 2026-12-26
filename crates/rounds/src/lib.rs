//! The rules of the Song League: who may pick which song, what counts and who leads.
//!
//! The screens show with them what the server decides with them, so both always agree.

mod league;
mod listening;
mod rules;

pub use league::{JoinProblem, LIMITS, League, Member, Pick, Standing};
pub use listening::Listening;
pub use rules::{
    DayList, Point, Rejection, Score, check, last_scoring_day, places, points, round_start, score,
};
