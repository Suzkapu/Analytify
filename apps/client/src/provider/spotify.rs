use crate::cache::Cache;
use analytify_auth::Problem;
use analytify_core::{RecentSource, Source, SourceError};
use analytify_platform as platform;
use analytify_spotify::{self as spotify, Access, AuthError, SpotifySource};

pub use spotify::{
    asks_for_server, draft, forget_connection, has_session, is_client_id, redirect_address,
    resume_sign_in, save_draft, saved_client_id, sign_out, take_answer,
};

pub const AVAILABLE: bool = true;

/// Spotify, together with what it answered before on this device.
pub async fn source(cache: &Cache) -> Option<Source> {
    let shelf = match spotify::owner().await {
        Ok(owner) => cache.open(&owner).await,
        Err(_) => None,
    };
    let live = Source::new(SpotifySource);
    Some(Source::new(RecentSource::new(
        live,
        platform::millis,
        shelf,
    )))
}

pub async fn sign_in(client: &str) -> Result<Option<String>, Problem> {
    let answer = spotify::sign_in(client, Access::Read).await;
    answer.map_err(problem)
}

/// Asks someone who is signed in to also allow new private playlists.
pub async fn allow_saving(client: &str) -> Result<Option<String>, Problem> {
    let answer = spotify::sign_in(client, Access::ReadAndSave).await;
    answer.map_err(problem)
}

/// Asks for a permission of its own for the server. The session here stays as it is.
pub async fn allow_collecting(client: &str) -> Result<Option<String>, Problem> {
    let answer = spotify::sign_in(client, Access::Collect).await;
    answer.map_err(problem)
}

/// Hands out what the server needs if the question was for it.
pub async fn finish_sign_in(answer: &str) -> Result<Option<String>, Problem> {
    let permit = spotify::finish_sign_in(answer).await.map_err(problem)?;
    let text = permit.map(|permit| serde_json::to_string(&permit));
    text.transpose().map_err(|_| Problem::Unreadable)
}

/// Shows the server who is signed in here.
pub async fn access() -> Result<String, SourceError> {
    spotify::access_token().await
}

fn problem(error: AuthError) -> Problem {
    match error {
        AuthError::InvalidId => Problem::InvalidId,
        AuthError::Storage => Problem::Storage,
        AuthError::Cancelled => Problem::Cancelled,
        AuthError::Source(SourceError::Reconnect) => Problem::Expired,
        AuthError::Source(SourceError::Busy | SourceError::UsedUp) => Problem::Busy,
        AuthError::Source(SourceError::Failed) => Problem::Failed,
        AuthError::Source(
            SourceError::Denied | SourceError::Permission | SourceError::Unsupported,
        ) => Problem::Denied,
        AuthError::Source(SourceError::Offline) => Problem::Offline,
        AuthError::Source(SourceError::Unreadable) => Problem::Unreadable,
    }
}
