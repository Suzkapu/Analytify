//! Who belongs to the Song League and how they prove it.
//!
//! There are no passwords and no email addresses. A link lets someone in once, and from then on
//! their device holds a session. A scrobbler has a key of its own that opens nothing else.
//!
//! This crate knows no network and no clock. Every rule about access lives here, so the server only
//! has to pass requests on.

mod club;
mod secret;

pub use club::{Club, DAY, Invitation, Member, Problem};
pub use secret::{Secret, mark};
