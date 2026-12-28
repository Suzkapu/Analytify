//! Who belongs together, and how people prove who they are.
//!
//! [`Club`] is the Song League. There are no passwords and no email addresses. A link lets someone
//! in once, and from then on their device holds a session. A scrobbler has a key of its own that
//! opens nothing else. [`Friends`] connects accounts that already exist, also with links only.
//!
//! This crate knows no network and no clock. Every rule about access lives here, so the server only
//! has to pass requests on.

mod club;
mod friends;
mod records;
mod secret;

pub use club::{Club, DAY, Invitation, Member, Problem};
pub use friends::{Face, Friend, Friends, OpenInvitation, Refusal};
pub use secret::{Secret, mark};
