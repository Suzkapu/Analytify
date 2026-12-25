use crate::{Delivery, Refused};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt;

fn hex(bytes: impl AsRef<[u8]>) -> String {
    let digits = bytes.as_ref().iter().map(|byte| format!("{byte:02x}"));
    digits.collect()
}

/// What a scrobbler proves itself with. The secret is shown once and only its mark is saved, so a
/// stolen database opens nothing.
pub struct Key {
    pub secret: String,
    pub mark: String,
}

impl Key {
    /// The bytes have to come from a safe source of chance. They are too long to guess, so the mark
    /// needs no slow calculation as it would for a password.
    pub fn new(random: [u8; 32]) -> Self {
        let secret = hex(random);
        Self {
            mark: mark(&secret),
            secret,
        }
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Key").finish_non_exhaustive()
    }
}

/// What a secret is saved and looked up as.
pub fn mark(secret: &str) -> String {
    hex(Sha256::digest(secret))
}

/// The secret in the `Authorization` header.
pub fn token(header: &str) -> Option<&str> {
    let mut words = header.split_whitespace();
    let scheme = words.next()?;
    let token = words.next()?;
    (scheme.eq_ignore_ascii_case("token") && words.next().is_none()).then_some(token)
}

fn text(code: u16, value: Value) -> (u16, String) {
    (code, value.to_string())
}

/// The status and text for a delivery. Skipped entries are no error, because the scrobbler would
/// send them again and again.
pub fn answer(result: &Result<Delivery, Refused>) -> (u16, String) {
    let error = match result {
        Ok(_) => return text(200, json!({ "status": "ok" })),
        Err(Refused::Unreadable) => "The listens cannot be read.",
        Err(Refused::TooMany) => "Too many listens at once.",
    };
    text(400, json!({ "code": 400, "error": error }))
}

/// The status and text when a scrobbler asks whether its key works. The name belongs to the key.
pub fn validated(name: Option<&str>) -> (u16, String) {
    let mut value = json!({ "code": 200, "valid": name.is_some() });
    if let Some(name) = name {
        value["user_name"] = name.into();
    }
    text(200, value)
}
