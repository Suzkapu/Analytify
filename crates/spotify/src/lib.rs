//! Reads music data directly from Spotify, without an Analytify server.
//!
//! Only current lists are shown. The app keeps the last answer to show it at once the next time, but
//! no history grows out of that. Nothing from Spotify is collected, compared or analysed here,
//! because the developer policy effective 7 January 2027 restricts that. The only thing it ever
//! writes is a new private playlist, after the person allowed it.

mod convert;
mod http;
mod session;
mod since;
mod source;
mod turn;
#[cfg(not(target_arch = "wasm32"))]
mod unattended;

pub use session::{
    Access, AuthError, Draft, Permit, access_token, asks_for_server, draft, finish_sign_in,
    forget_connection, has_session, is_client_id, owner, redirect_address, resume_sign_in,
    save_draft, saved_client_id, sign_in, sign_out, take_answer,
};
pub use source::SpotifySource;
#[cfg(not(target_arch = "wasm32"))]
pub use unattended::{Addresses, Clock, Grant, Keep, Unattended, whose};
