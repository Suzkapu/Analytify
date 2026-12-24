use analytify_auth::Problem;
use analytify_core::{Source, SourceError};
use analytify_spotify::{self as spotify, AuthError, SpotifySource};

pub use spotify::{
    draft, forget_connection, has_session, redirect_address, resume_sign_in, save_draft,
    saved_client_id, sign_out, take_answer,
};

pub const AVAILABLE: bool = true;

pub fn source() -> Option<Source> {
    Some(Source::new(SpotifySource))
}

pub async fn sign_in(client: &str) -> Result<Option<String>, Problem> {
    spotify::sign_in(client).await.map_err(problem)
}

pub async fn finish_sign_in(answer: &str) -> Result<(), Problem> {
    spotify::finish_sign_in(answer).await.map_err(problem)
}

fn problem(error: AuthError) -> Problem {
    match error {
        AuthError::InvalidId => Problem::InvalidId,
        AuthError::Storage => Problem::Storage,
        AuthError::Cancelled => Problem::Cancelled,
        AuthError::Source(SourceError::Reconnect) => Problem::Expired,
        AuthError::Source(SourceError::Busy) => Problem::Busy,
        AuthError::Source(SourceError::Denied | SourceError::Unsupported) => Problem::Denied,
        AuthError::Source(SourceError::Offline) => Problem::Offline,
    }
}
