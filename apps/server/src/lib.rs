//! Holds the music of people who switched on sync, and asks Spotify every hour for those who
//! switched on collecting.
//!
//! It never speaks HTTPS itself. A web server in front of it does that and passes requests on.

mod friends;
mod house;
mod office;
mod provider;
mod round;
mod spotify;
mod web;

pub use friends::Wish;
pub use house::{Collecting, Found, House, Problem, Room, Status};
pub use office::{Office, here};
pub use provider::{Keep, Provider};
pub use spotify::Spotify;
pub use web::serve;
