use crate::stats::Item;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use web_sys::{window, UrlSearchParams};

pub type Result<T> = std::result::Result<T, &'static str>;
const STORAGE: &str = "Browser storage unavailable. Allow site data to connect.";
const NETWORK: &str = "Spotify is unavailable. Check your connection and retry.";
const RECONNECT: &str = "Please reconnect Spotify.";
const CANCEL: &str = "Spotify sign-in canceled or expired. Try again.";

fn store(local: bool) -> Result<web_sys::Storage> {
    let w = window().unwrap();
    if local {
        w.local_storage()
    } else {
        w.session_storage()
    }
    .ok()
    .flatten()
    .ok_or(STORAGE)
}
pub fn get(key: &str) -> String {
    store(key != "session" && key != "pending" && key != "draft")
        .ok()
        .and_then(|s| s.get_item(key).ok().flatten())
        .unwrap_or_default()
}
pub fn put(key: &str, value: &str) -> Result<()> {
    let s = store(key != "session" && key != "pending" && key != "draft")?;
    if value.is_empty() {
        s.remove_item(key)
    } else {
        s.set_item(key, value)
    }
    .map_err(|_| STORAGE)
}
pub fn redirect() -> String {
    format!(
        "{}/callback",
        window().unwrap().location().origin().unwrap()
    )
}
fn random() -> String {
    let mut bytes = [0; 32];
    window()
        .unwrap()
        .crypto()
        .unwrap()
        .get_random_values_with_u8_array(&mut bytes)
        .unwrap();
    URL_SAFE_NO_PAD.encode(bytes)
}
fn params(values: &[(&str, &str)]) -> String {
    let p = UrlSearchParams::new().unwrap();
    for (key, value) in values {
        p.append(key, value);
    }
    p.to_string().into()
}
pub fn login(id: &str) -> Result<()> {
    if id.len() != 32 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Enter the 32-character client ID from your Spotify dashboard.");
    }
    let verifier = random();
    let state = random();
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    put("pending", &format!("{state}:{verifier}:{id}"))?;
    let query = params(&[
        ("client_id", id),
        ("response_type", "code"),
        ("redirect_uri", &redirect()),
        ("state", &state),
        ("code_challenge_method", "S256"),
        ("code_challenge", &challenge),
        (
            "scope",
            "user-top-read user-read-recently-played user-read-private",
        ),
    ]);
    window()
        .unwrap()
        .location()
        .assign(&format!("https://accounts.spotify.com/authorize?{query}"))
        .map_err(|_| NETWORK)
}

#[derive(Serialize, Deserialize, Default)]
struct Session {
    access: String,
    refresh: String,
    client: String,
    expires: f64,
    account: String,
}

async fn exchange(client: &str, fields: &[(&str, &str)]) -> Result<Session> {
    let response = Request::post("https://accounts.spotify.com/api/token")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!("client_id={client}&{}", params(fields)))
        .map_err(|_| NETWORK)?
        .send()
        .await
        .map_err(|_| NETWORK)?;
    if !response.ok() {
        return Err(RECONNECT);
    }
    let data: Value = response.json().await.map_err(|_| NETWORK)?;
    Ok(Session {
        access: data["access_token"].as_str().ok_or(RECONNECT)?.into(),
        refresh: data["refresh_token"].as_str().unwrap_or_default().into(),
        client: client.into(),
        expires: js_sys::Date::now() + data["expires_in"].as_f64().ok_or(RECONNECT)? * 1000.,
        account: String::new(),
    })
}
async fn api(token: &str, path: &str) -> Result<Value> {
    let response = Request::get(&format!("https://api.spotify.com/v1/me{path}"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|_| NETWORK)?;
    match response.status() {
        401 => Err(RECONNECT),
        403 => Err("Spotify denied access. Check your app’s allowed users and permissions."),
        429 => Err("Spotify request limit reached. Retry later."),
        200 => response.json().await.map_err(|_| NETWORK),
        _ => Err(NETWORK),
    }
}
pub async fn verify() -> Result<bool> {
    let win = window().unwrap();
    let loc = win.location();
    let mut session = if loc.pathname().unwrap() == "/callback" {
        let query = UrlSearchParams::new_with_str(&loc.search().unwrap()).map_err(|_| CANCEL)?;
        win.history()
            .unwrap()
            .replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some("/"))
            .map_err(|_| CANCEL)?;
        let pending = get("pending");
        put("pending", "")?;
        let mut parts = pending.split(':');
        let state = parts.next().ok_or(CANCEL)?;
        if state.is_empty() || query.get("state").as_deref() != Some(state) {
            return Err(CANCEL);
        }
        let verifier = parts.next().ok_or(CANCEL)?;
        let client = parts.next().ok_or(CANCEL)?;
        exchange(
            client,
            &[
                ("grant_type", "authorization_code"),
                ("code", &query.get("code").ok_or(CANCEL)?),
                ("code_verifier", verifier),
                ("redirect_uri", &redirect()),
            ],
        )
        .await?
    } else {
        if get("session").is_empty() {
            return Ok(false);
        }
        serde_json::from_str(&get("session")).map_err(|_| RECONNECT)?
    };
    if session.expires <= js_sys::Date::now() + 30000. {
        let mut new = exchange(
            &session.client,
            &[
                ("grant_type", "refresh_token"),
                ("refresh_token", &session.refresh),
            ],
        )
        .await?;
        if new.refresh.is_empty() {
            new.refresh = session.refresh;
        }
        new.account = session.account;
        session = new;
    }
    let user = api(&session.access, "").await?;
    let id = user["id"].as_str().ok_or(RECONNECT)?;
    if !crate::stats::same_account(&session.account, id) {
        return Err(RECONNECT);
    }
    session.account = id.into();
    put("client", &session.client)?;
    put("draft", "")?;
    put("session", &serde_json::to_string(&session).unwrap())?;
    Ok(true)
}
pub fn date_time(date: &js_sys::Date) -> String {
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date(),
        date.get_hours(),
        date.get_minutes()
    )
}
pub async fn fetch(category: usize, period: usize) -> Result<Vec<Item>> {
    let mut session: Session = serde_json::from_str(&get("session")).map_err(|_| RECONNECT)?;
    if session.expires <= js_sys::Date::now() + 30000. {
        verify().await?;
        session = serde_json::from_str(&get("session")).map_err(|_| RECONNECT)?;
    }
    let mut rows = Vec::new();
    loop {
        let path = if category == 3 {
            "/player/recently-played?limit=50".into()
        } else {
            format!(
                "/top/{}?time_range={}&limit=50&offset={}",
                if category == 0 { "tracks" } else { "artists" },
                ["short_term", "medium_term", "long_term"][period],
                rows.len()
            )
        };
        let data = api(&session.access, &path).await?;
        let items = data["items"].as_array().ok_or(NETWORK)?;
        for item in items {
            let music = if category == 3 { &item["track"] } else { item };
            let cover = if category == 1 {
                music
            } else {
                &music["album"]
            };
            let url = music["external_urls"]["spotify"]
                .as_str()
                .unwrap_or_default();
            rows.push(Item {
                name: music["name"].as_str().unwrap_or("Unavailable").into(),
                subtitle: music["artists"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a["name"].as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
                image: cover["images"][0]["url"]
                    .as_str()
                    .filter(|s| s.starts_with("https://i.scdn.co/"))
                    .unwrap_or_default()
                    .into(),
                url: if url.starts_with("https://open.spotify.com/") {
                    url.into()
                } else {
                    String::new()
                },
                played: item["played_at"]
                    .as_str()
                    .map(|t| date_time(&js_sys::Date::new(&t.into())))
                    .unwrap_or_default(),
                share: None,
            });
        }
        if category == 3 || items.is_empty() || !data["next"].is_string() || rows.len() >= 100 {
            break;
        }
    }
    Ok(rows)
}
