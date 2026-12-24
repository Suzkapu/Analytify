//! Reads music data directly from Spotify, without an Analytify server.
//!
//! Only current lists are shown. Nothing from Spotify is saved, compared or analysed here,
//! because the developer policy effective 7 January 2027 restricts that.

mod convert;
mod http;
mod session;
mod source;

pub use session::{
    AuthError, Draft, draft, finish_sign_in, forget_connection, has_session, is_client_id,
    redirect_address, resume_sign_in, save_draft, saved_client_id, sign_in, sign_out, take_answer,
};
pub use source::SpotifySource;
