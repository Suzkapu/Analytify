use crate::{Delivery, Refused};
use serde_json::{Value, json};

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
