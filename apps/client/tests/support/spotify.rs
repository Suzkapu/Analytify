//! Intercept the external requests before they leave the disposable browser.
use super::Browser;
use serde_json::{Value, json};

#[derive(Default)]
pub(super) struct Fixtures {
    attempts: usize,
    /// Spotify no longer accepts the running sign-in.
    ended: bool,
    token: Value,
    profile: Value,
    songs: Value,
    playlists: Value,
}

impl Browser {
    pub fn simulate_spotify(&mut self) {
        // Fetch.fulfillRequest takes base64. Only these invented ASCII responses are encoded.
        let mut encode = |value: Value| self.js(&format!("btoa({})", json!(value.to_string())));
        self.fixtures = Fixtures {
            attempts: 0,
            ended: false,
            token: encode(json!({"access_token":"sample-only","expires_in":3600})),
            profile: encode(json!({"id":"invented-profile"})),
            songs: encode(
                json!({"items":[{"id":"test-song","name":"Invented Orbit"}],"next":null,"total":1}),
            ),
            playlists: encode(json!({"items":[],"next":null,"total":0})),
        };
        self.call(
            "Fetch.enable",
            json!({"patterns":[{"urlPattern":"https://*"}]}),
        );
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
            let answer = if self.fixtures.attempts == 0 {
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

        let body = match (
            request["method"].as_str().unwrap(),
            url.split('?').next().unwrap(),
        ) {
            ("OPTIONS", _) => Value::String(String::new()),
            ("POST", "https://accounts.spotify.com/api/token") => self.fixtures.token.clone(),
            ("GET", "https://api.spotify.com/v1/me") => self.fixtures.profile.clone(),
            ("GET", "https://api.spotify.com/v1/me/top/tracks") => self.fixtures.songs.clone(),
            ("GET", "https://api.spotify.com/v1/me/tracks") => self.fixtures.playlists.clone(),
            ("GET", "https://api.spotify.com/v1/me/playlists") => self.fixtures.playlists.clone(),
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
