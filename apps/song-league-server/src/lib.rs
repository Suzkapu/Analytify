//! The server of the Song League without Spotify. It lets friends in by link and receives the plays
//! of their scrobblers.
//!
//! It never speaks HTTPS itself. A web server in front of it does that and passes requests on.

mod house;
mod office;
mod web;

pub use house::House;
pub use office::{Office, now};
pub use web::serve;
