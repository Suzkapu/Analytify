//! Understands what scrobblers send. They all speak the language of ListenBrainz, and most let
//! people enter another address to send to.
//!
//! This crate knows no network and no database. Whoever runs the server hands over the text.

mod connection;
mod delivery;
mod service;
mod song;

pub use connection::{Key, answer, mark, token, validated};
pub use delivery::{Delivery, Refused, read};
