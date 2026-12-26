//! Intercept the external requests before they leave the disposable browser.
use super::Browser;
use serde_json::{Value, json};

#[derive(Default)]
pub struct Fixtures {
    attempts: usize,
    /// The person says no at these visits to the sign-in page.
    pub denied: Vec<usize>,
    /// How often the answer to a new playlist gets lost.
    pub lost: usize,
    /// The connection drops when the person comes back with a yes.
    pub token_lost: bool,
    /// Everything the app wrote, with the last part of the address.
    pub written: Vec<(String, Value)>,
    may_save: bool,
    /// How often the app asked for the list of playlists.
    pub library: usize,
    /// How often the app asked for a new token without the sign-in page.
    pub renewed: usize,
    /// The next renewal waits here until `let_renewal_go`.
    pub hold_renewal: bool,
    pub held: Option<Value>,
    /// Spotify no longer accepts the running sign-in.
    ended: bool,
    token: Value,
    token_to_save: Value,
    profile: Value,
    songs: Value,
    playlists: Value,
    content: Value,
    created: Value,
}

impl Browser {
    pub fn simulate_spotify(&mut self) {
        // Fetch.fulfillRequest takes base64. Only these invented ASCII responses are encoded.
        let mut encode = |value: Value| self.js(&format!("btoa({})", json!(value.to_string())));
        let scope = "user-top-read playlist-read-private";
        let token =
            |scope: &str| json!({"access_token":"sample-only","expires_in":3600,"scope":scope});
        let song = |n: u32| json!({"id":format!("s{n}"),"uri":format!("spotify:track:s{n}"),"name":format!("Invented {n}")});
        let mut items: Vec<_> = (0..102)
            .map(|n| json!({"added_at":"2026-05-01T08:00:00Z","item":song(n)}))
            .collect();
        items[1]["item"] = json!({"id":null,"uri":"spotify:local:demo","name":"Invented Demo Tape","duration_ms":null,
            "external_urls":null,"artists":[{"id":null,"name":null}],"album":{"id":null,"name":null,"images":[]}});
        // Spotify sends the old field names next to the new ones.
        for item in &mut items {
            item["track"] = item["item"].clone();
        }
        self.fixtures = Fixtures {
            denied: vec![0],
            token: encode(token(scope)),
            token_to_save: encode(token(&format!("{scope} playlist-modify-private"))),
            playlists: encode(
                json!({"items":[null,{"id":"mix","name":"Invented Mix","owner":{"id":"invented-profile"},"items":{"total":102},"tracks":{"total":102}}],"next":null,"total":1}),
            ),
            content: encode(json!({"items":items,"next":null,"total":102})),
            created: encode(
                json!({"id":"new","external_urls":{"spotify":"https://open.spotify.com/playlist/new"}}),
            ),
            profile: encode(json!({"id":"invented-profile","account_id":"acc1"})),
            songs: encode(
                json!({"items":[{"id":"test-song","name":"Invented Orbit"}],"next":null,"total":1}),
            ),
            ..Default::default()
        };
        self.call(
            "Fetch.enable",
            json!({"patterns":[{"urlPattern":"https://*"}]}),
        );
    }

    pub fn let_renewal_go(&mut self) {
        self.fixtures.hold_renewal = false;
        let event = self.fixtures.held.take().expect("nobody renews");
        self.answer(&event);
    }

    /// Spotify refuses everything until the next sign-in.
    pub fn end_spotify_sign_in(&mut self) {
        self.fixtures.ended = true;
    }

    pub(super) fn answer(&mut self, event: &Value) {
        let request = &event["request"];
        let url = request["url"].as_str().unwrap();
        let id = &event["requestId"];
        if let Some(query) = url.strip_prefix("https://accounts.spotify.com/authorize?") {
            let state = query
                .split('&')
                .find_map(|p| p.strip_prefix("state="))
                .unwrap();
            self.fixtures.may_save = query.contains("playlist-modify-private");
            let answer = if self.fixtures.denied.contains(&self.fixtures.attempts) {
                "error=access_denied"
            } else {
                "code=invented"
            };
            self.fixtures.attempts += 1;
            self.fixtures.ended = false;
            let location = format!("{}/callback?{answer}&state={state}", self.site.origin);
            self.send(
                "Fetch.fulfillRequest",
                json!({"requestId":id,"responseCode":302,
                "responseHeaders":[{"name":"Location","value":location}]}),
            );
            return;
        }

        let method = request["method"].as_str().unwrap();
        let bare = url.split('?').next().unwrap();
        if method == "POST" && bare.starts_with("https://api.spotify.com/") {
            let sent = serde_json::from_str(request["postData"].as_str().unwrap()).unwrap();
            let name = bare.trim_start_matches("https://api.spotify.com/v1/");
            self.fixtures.written.push((name.into(), sent));
            if name == "me/playlists" && self.fixtures.lost > 0 {
                self.fixtures.lost -= 1;
                let lost = json!({"requestId":id,"errorReason":"ConnectionReset"});
                self.send("Fetch.failRequest", lost);
                return;
            }
        }
        if self.fixtures.token_lost && bare == "https://accounts.spotify.com/api/token" {
            self.fixtures.token_lost = false;
            let lost = json!({"requestId":id,"errorReason":"ConnectionReset"});
            self.send("Fetch.failRequest", lost);
            return;
        }
        if method == "GET" && bare == "https://api.spotify.com/v1/me/playlists" {
            self.fixtures.library += 1;
        }
        let renews = |body: &str| body.contains("grant_type=refresh_token");
        if request["postData"].as_str().is_some_and(renews) {
            if self.fixtures.hold_renewal {
                self.fixtures.held = Some(event.clone());
                return;
            }
            self.fixtures.renewed += 1;
        }
        let fixtures = &self.fixtures;
        let body = match (method, bare) {
            ("OPTIONS", _) => Value::String(String::new()),
            ("POST", "https://accounts.spotify.com/api/token") if fixtures.may_save => {
                fixtures.token_to_save.clone()
            }
            ("POST", "https://accounts.spotify.com/api/token") => self.fixtures.token.clone(),
            ("POST", _) => fixtures.created.clone(),
            ("GET", "https://api.spotify.com/v1/me/playlists") => fixtures.playlists.clone(),
            ("GET", "https://api.spotify.com/v1/me/tracks") => fixtures.songs.clone(),
            ("GET", "https://api.spotify.com/v1/playlists/mix/items") => fixtures.content.clone(),
            ("GET", "https://api.spotify.com/v1/me") => self.fixtures.profile.clone(),
            ("GET", "https://api.spotify.com/v1/me/top/tracks") => self.fixtures.songs.clone(),
            _ => panic!("Unexpected external request in simulated sign-in"),
        };
        let refused = self.fixtures.ended && request["method"] == "GET";
        self.send(
            "Fetch.fulfillRequest",
            json!({"requestId":id,"responseCode":if refused { 401 } else { 200 },"body":body,
            "responseHeaders":[
                {"name":"Content-Type","value":"application/json"},
                {"name":"Access-Control-Allow-Origin","value":self.site.origin},
                {"name":"Access-Control-Allow-Headers","value":"Authorization, Content-Type"},
                {"name":"Access-Control-Allow-Methods","value":"GET, POST, OPTIONS"}
            ]}),
        );
    }
}
