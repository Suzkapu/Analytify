//! The app without a music service.

use crate::cache::Cache;
use analytify_auth::Problem;
use analytify_core::{Source, SourceError};

pub const AVAILABLE: bool = false;

pub async fn source(_: &Cache) -> Option<Source> {
    None
}
pub fn take_answer() -> Option<String> {
    None
}
pub fn has_session() -> bool {
    false
}
pub fn saved_client_id() -> Option<String> {
    None
}
pub fn redirect_address() -> String {
    String::new()
}
pub fn draft() -> String {
    String::new()
}
pub fn is_client_id(_: &str) -> bool {
    false
}
pub fn save_draft(_: &str) {}
pub async fn sign_in(_: &str) -> Result<Option<String>, Problem> {
    Ok(None)
}
pub async fn allow_saving(_: &str) -> Result<Option<String>, Problem> {
    Ok(None)
}
pub async fn resume_sign_in() -> Option<String> {
    None
}
pub async fn allow_collecting(_: &str) -> Result<Option<String>, Problem> {
    Ok(None)
}
pub fn asks_for_server() -> bool {
    false
}
pub async fn access() -> Result<String, SourceError> {
    Err(SourceError::Unsupported)
}
pub async fn finish_sign_in(_: &str) -> Result<Option<String>, Problem> {
    Err(Problem::Cancelled)
}
pub fn sign_out() {}
pub fn forget_connection() {}
