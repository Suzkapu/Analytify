//! Remembers what a source forgets. Works the same in the app and on a server.

mod kept;
mod window;

pub use kept::{KeptSource, NotKept, Report};
