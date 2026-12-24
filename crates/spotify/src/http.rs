use analytify_core::SourceError;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Turns a status code into something a screen can explain.
#[cfg_attr(not(any(feature = "native", target_arch = "wasm32")), allow(dead_code))]
fn error_for(status: u16) -> SourceError {
    match status {
        400 | 401 => SourceError::Reconnect,
        403 | 404 => SourceError::Denied,
        429 => SourceError::Busy,
        _ => SourceError::Offline,
    }
}

/// Like `error_for`, but only the token address answers 400 to an expired sign-in.
#[cfg_attr(not(any(feature = "native", target_arch = "wasm32")), allow(dead_code))]
fn api_error_for(status: u16) -> SourceError {
    match status {
        400 => SourceError::Denied,
        status => error_for(status),
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use gloo_net::http::{Request, Response};

    async fn read<T: DeserializeOwned>(
        response: Result<Response, gloo_net::Error>,
        error_for: fn(u16) -> SourceError,
    ) -> Result<T, SourceError> {
        let response = response.map_err(|_| SourceError::Offline)?;
        if !response.ok() {
            return Err(error_for(response.status()));
        }
        response.json().await.map_err(|_| SourceError::Offline)
    }

    pub async fn get<T: DeserializeOwned>(url: &str, token: &str) -> Result<T, SourceError> {
        read(
            Request::get(url)
                .header("Authorization", &format!("Bearer {token}"))
                .send()
                .await,
            api_error_for,
        )
        .await
    }

    pub async fn post_json<T: DeserializeOwned>(
        url: &str,
        token: &str,
        body: &Value,
    ) -> Result<T, SourceError> {
        let request = Request::post(url)
            .header("Authorization", &format!("Bearer {token}"))
            .json(body)
            .map_err(|_| SourceError::Offline)?;
        read(request.send().await, api_error_for).await
    }

    pub async fn post_form<T: DeserializeOwned>(url: &str, body: String) -> Result<T, SourceError> {
        let request = Request::post(url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .map_err(|_| SourceError::Offline)?;
        read(request.send().await, error_for).await
    }
}
#[cfg(target_arch = "wasm32")]
pub use web::{get, post_form, post_json};

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native {
    use super::*;
    use reqwest::{Client, RequestBuilder};
    use std::{sync::OnceLock, time::Duration};

    fn client() -> &'static Client {
        static CLIENT: OnceLock<Client> = OnceLock::new();
        CLIENT.get_or_init(|| {
            Client::builder()
                .https_only(true)
                .timeout(Duration::from_secs(20))
                .build()
                .expect("the certificates are part of the app")
        })
    }

    async fn read<T: DeserializeOwned>(
        request: RequestBuilder,
        error_for: fn(u16) -> SourceError,
    ) -> Result<T, SourceError> {
        let response = request.send().await.map_err(|_| SourceError::Offline)?;
        if !response.status().is_success() {
            return Err(error_for(response.status().as_u16()));
        }
        let body = response.bytes().await.map_err(|_| SourceError::Offline)?;
        serde_json::from_slice(&body).map_err(|_| SourceError::Offline)
    }

    pub async fn get<T: DeserializeOwned>(url: &str, token: &str) -> Result<T, SourceError> {
        read(client().get(url).bearer_auth(token), api_error_for).await
    }

    pub async fn post_json<T: DeserializeOwned>(
        url: &str,
        token: &str,
        body: &Value,
    ) -> Result<T, SourceError> {
        let request = client().post(url).bearer_auth(token);
        let request = request.header("Content-Type", "application/json");
        read(request.body(body.to_string()), api_error_for).await
    }

    pub async fn post_form<T: DeserializeOwned>(url: &str, body: String) -> Result<T, SourceError> {
        let kind = "application/x-www-form-urlencoded";
        let request = client().post(url).header("Content-Type", kind);
        read(request.body(body), error_for).await
    }
}
#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
pub use native::{get, post_form, post_json};

#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
pub async fn get<T: DeserializeOwned>(_: &str, _: &str) -> Result<T, SourceError> {
    Err(SourceError::Offline)
}
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
pub async fn post_form<T: DeserializeOwned>(_: &str, _: String) -> Result<T, SourceError> {
    Err(SourceError::Offline)
}

#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
pub async fn post_json<T: DeserializeOwned>(_: &str, _: &str, _: &Value) -> Result<T, SourceError> {
    Err(SourceError::Offline)
}

/// Percent-encodes a value for a query or a form.
pub fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

pub fn form(fields: &[(&str, &str)]) -> String {
    let pairs: Vec<_> = fields
        .iter()
        .map(|(key, value)| format!("{key}={}", encode(value)))
        .collect();
    pairs.join("&")
}

/// Reads one value from `?a=1&b=2`. The values we look for never contain escapes.
pub fn query_value<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_forms_and_reads_queries() {
        assert_eq!(
            form(&[("scope", "a b"), ("redirect_uri", "https://x.y/z")]),
            "scope=a%20b&redirect_uri=https%3A%2F%2Fx.y%2Fz"
        );
        assert_eq!(query_value("?code=1&state=abc", "state"), Some("abc"));
        assert_eq!(query_value("?error=access_denied", "code"), None);
    }

    #[test]
    fn status_codes_lead_to_the_right_next_step() {
        assert_eq!(error_for(401), SourceError::Reconnect);
        assert_eq!(error_for(403), SourceError::Denied);
        assert_eq!(error_for(429), SourceError::Busy);
        assert_eq!(error_for(502), SourceError::Offline);
        assert_eq!(error_for(400), SourceError::Reconnect);
        assert_eq!(api_error_for(400), SourceError::Denied);
        assert_eq!(api_error_for(401), SourceError::Reconnect);
    }
}
