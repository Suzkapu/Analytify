//! Intercept the external requests before they leave the disposable browser.
use super::Browser;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A picture that Spotify no longer has.
const GONE: &str = "https://i.scdn.co/image/gone";
const PICTURE: &str = "https://i.scdn.co/image/invented";
/// A single brown dot.
const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGNocFAAAAIkAOGrWWInAAAAAElFTkSuQmCC";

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
    /// Pages of the liked songs by their address, see `like_songs`.
    liked: BTreeMap<String, Value>,
    mark: Value,
    /// Every page of the liked songs that the app asked for.
    pub liked_asked: Vec<String>,
    /// How often the app asked for the songs of the playlist "mix".
    pub content_asked: usize,
    /// The IDs in every question about artists. Spotify counts each ID, so none may repeat.
    pub artists_asked: Vec<String>,
    artist: Value,
    artists: Value,
    /// Spotify refuses questions about artists: only those about several at once, or all of them.
    pub no_artists: Option<bool>,
    /// Spotify wants a short break before it answers these requests for liked songs.
    pub busy: Vec<usize>,
    /// The connection drops during these requests for liked songs.
    pub dropped: Vec<usize>,
    /// The page of liked songs that starts here gets no answer until `let_liked_go`.
    pub stuck_at: Option<usize>,
    stuck: Option<Value>,
    /// Spotify no longer accepts the running sign-in.
    ended: bool,
    token: Value,
    token_to_save: Value,
    profile: Value,
    songs: Value,
    top_artists: Value,
    plays: Value,
    playlists: Value,
    content: Value,
    created: Value,
}

impl Browser {
    pub fn simulate_spotify(&mut self) {
        // Fetch.fulfillRequest takes base64. Only these invented ASCII responses are encoded.
        let mut encode = |value: Value| self.js(&format!("btoa({})", json!(value.to_string())));
        let scope = "user-top-read playlist-read-private";
        let token = |scope: &str| json!({"access_token":"sample-only","expires_in":3600,"scope":scope,"refresh_token":"next"});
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
                json!({"items":[null,{"id":"mix","name":"Invented Mix","snapshot_id":"v1","owner":{"id":"invented-profile"},"items":{"total":102},"tracks":{"total":102}}],"next":null,"total":1}),
            ),
            content: encode(json!({"items":items,"next":null,"total":102})),
            mark: encode(json!({"snapshot_id":"v1"})),
            created: encode(
                json!({"id":"new","external_urls":{"spotify":"https://open.spotify.com/playlist/new"}}),
            ),
            profile: encode(json!({"id":"invented-profile","account_id":"acc1"})),
            plays: encode(json!({"items":[
                {"played_at":super::server::this_hour(),"track":{"id":"test-song","name":"Invented Orbit"}}
            ]})),
            songs: encode(
                json!({"items":[{"id":"test-song","name":"Invented Orbit","album":{"id":"gone","name":"Invented Album",
                    "images":[{"url":GONE,"width":300}]}}],"next":null,"total":1}),
            ),
            ..Default::default()
        };
        self.top_artists(true);
        self.call(
            "Fetch.enable",
            json!({"patterns":[{"urlPattern":"https://*"}]}),
        );
        self.like_songs(1);
        let artist = json!({"id":"a1","name":"Mira Vale","type":"artist","uri":"spotify:artist:a1",
            "href":"https://api.spotify.com/v1/artists/a1",
            "external_urls":{"spotify":"https://open.spotify.com/artist/a1"},
            "images":[{"url":PICTURE,"height":320,"width":320}]});
        let artists = json!({ "artists": [artist] });
        self.fixtures.artists = self.js(&format!("btoa({})", json!(artists.to_string())));
        self.fixtures.artist = self.js(&format!("btoa({})", json!(artist.to_string())));
    }

    /// Two artists, one of them without any genre. Spotify can also leave the whole field out.
    pub fn top_artists(&mut self, with_genres: bool) {
        let mut items = json!([
            {"id":"a1","name":"Mira Vale","genres":["dream pop","indie"]},
            {"id":"a2","name":"Juno Falk","genres":[]}
        ]);
        if !with_genres {
            for artist in items.as_array_mut().unwrap() {
                artist.as_object_mut().unwrap().remove("genres");
            }
        }
        let page = json!({"items":items,"next":null,"total":2});
        self.fixtures.top_artists = self.js(&format!("btoa({})", json!(page.to_string())));
    }

    pub fn like_songs(&mut self, count: usize) {
        self.like_more(0, count);
    }

    /// New liked songs come before the others. Spotify hands out 50 at once, and each entry looks as documented on
    /// 26 December 2026. Everything in it is invented.
    pub fn like_more(&mut self, new: usize, before: usize) {
        let count = new + before;
        let api = "https://api.spotify.com/v1/me/tracks";
        let link = |kind: &str, id: &str| json!({"spotify":format!("https://open.spotify.com/{kind}/{id}")});
        let song = |n: usize| {
            let artist = json!({"id":"a1","name":"Mira Vale","type":"artist","uri":"spotify:artist:a1",
                "href":"https://api.spotify.com/v1/artists/a1","external_urls":link("artist", "a1")});
            let (id, name) = match n.checked_sub(new) {
                Some(n) => (format!("l{n}"), format!("Liked {n}")),
                None => (format!("n{n}"), format!("Newly liked {n}")),
            };
            json!({"added_at":"2026-05-01T08:00:00Z","track":{
                "album":{"album_type":"album","total_tracks":9,"available_markets":["AT"],"id":"b1",
                    "external_urls":link("album", "b1"),"href":"https://api.spotify.com/v1/albums/b1",
                    "images":[],"name":"Ufer","release_date":"2024-03","release_date_precision":"month",
                    "type":"album","uri":"spotify:album:b1","artists":[artist]},
                "artists":[artist],"available_markets":["AT"],"disc_number":1,"duration_ms":187_900,
                "explicit":false,"external_ids":{"isrc":"ATX012600001"},"external_urls":link("track", &id),
                "href":format!("https://api.spotify.com/v1/tracks/{id}"),"id":id,"is_playable":true,
                "name":name,"popularity":0,"preview_url":null,"track_number":1,
                "type":"track","uri":format!("spotify:track:{id}"),"is_local":false}})
        };
        let address = |from: usize| format!("{api}?offset={from}&limit=50&locale=de-AT,de;q%3D0.9");
        let mut pages = vec![(format!("{api}?limit=1"), 0, 1)];
        pages.extend((0..count.max(1)).step_by(50).map(|from| match from {
            0 => (format!("{api}?limit=50"), 0, 50),
            from => (address(from), from, 50),
        }));
        for (url, from, limit) in pages {
            let to = (from + limit).min(count);
            let page = json!({"href":url,"limit":limit,"offset":from,"previous":null,"total":count,
                "next":(to < count).then(|| address(to)),"items":(from..to).map(song).collect::<Vec<_>>()});
            let page = self.js(&format!("btoa({})", json!(page.to_string())));
            self.fixtures.liked.insert(url, page);
        }
    }

    pub fn let_renewal_go(&mut self) {
        self.fixtures.hold_renewal = false;
        let event = self.fixtures.held.take().expect("nobody renews");
        self.answer(&event);
    }

    /// The answer that a page of liked songs was waiting for.
    pub fn let_liked_go(&mut self) {
        self.fixtures.stuck_at = None;
        let event = self.fixtures.stuck.take().expect("nobody waits");
        self.fixtures.liked_asked.pop();
        self.answer(&event);
    }

    /// Spotify refuses everything until the next sign-in.
    pub fn end_spotify_sign_in(&mut self) {
        self.fixtures.ended = true;
    }

    pub(super) fn answer(&mut self, event: &Value) {
        let request = &event["request"];
        // The library for requests on the website ends every address with this.
        let url = request["url"].as_str().unwrap().trim_end_matches('&');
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

        if url == GONE {
            let gone = json!({"requestId":id,"responseCode":404});
            self.send("Fetch.fulfillRequest", gone);
            return;
        }
        if url == PICTURE {
            let headers = json!([{"name":"Content-Type","value":"image/png"}]);
            self.send(
                "Fetch.fulfillRequest",
                json!({"requestId":id,"responseCode":200,"responseHeaders":headers,"body":PNG}),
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
        let mut busy = false;
        if method == "GET" && url.contains("/v1/me/tracks?") && !url.ends_with("limit=1") {
            self.fixtures.liked_asked.push(url.into());
            busy = self
                .fixtures
                .busy
                .contains(&self.fixtures.liked_asked.len());
            let stuck = self.fixtures.stuck_at;
            if stuck.is_some_and(|at| url.contains(&format!("offset={at}&"))) {
                self.fixtures.stuck = Some(event.clone());
                return;
            }
            let count = self.fixtures.liked_asked.len();
            if self.fixtures.dropped.contains(&count) {
                let lost = json!({"requestId":id,"errorReason":"ConnectionReset"});
                self.send("Fetch.failRequest", lost);
                return;
            }
        }
        if method == "GET" && bare == "https://api.spotify.com/v1/artists" {
            let ids = url.split_once("ids=").unwrap().1;
            self.fixtures.artists_asked.push(ids.into());
        }
        let no_artists = match self.fixtures.no_artists {
            Some(all) => bare.ends_with("/v1/artists") || all && bare.contains("/v1/artists/"),
            None => false,
        };
        let renews = |body: &str| body.contains("grant_type=refresh_token");
        if request["postData"].as_str().is_some_and(renews) {
            if self.fixtures.hold_renewal {
                self.fixtures.held = Some(event.clone());
                return;
            }
            self.fixtures.renewed += 1;
        }
        if method == "GET" && bare.ends_with("/playlists/mix/items") {
            self.fixtures.content_asked += 1;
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
            ("GET", "https://api.spotify.com/v1/me/tracks") => fixtures
                .liked
                .get(url)
                .unwrap_or_else(|| panic!("{url} is no page of the liked songs"))
                .clone(),
            ("GET", "https://api.spotify.com/v1/playlists/mix") => {
                assert!(url.ends_with("?fields=snapshot_id"), "{url}");
                fixtures.mark.clone()
            }
            ("GET", "https://api.spotify.com/v1/playlists/mix/items") => fixtures.content.clone(),
            ("GET", "https://api.spotify.com/v1/artists") => fixtures.artists.clone(),
            ("GET", "https://api.spotify.com/v1/artists/a1") => fixtures.artist.clone(),
            ("GET", "https://api.spotify.com/v1/me") => self.fixtures.profile.clone(),
            ("GET", "https://api.spotify.com/v1/me/top/tracks") => self.fixtures.songs.clone(),
            ("GET", "https://api.spotify.com/v1/me/top/artists") => fixtures.top_artists.clone(),
            ("GET", "https://api.spotify.com/v1/me/player/recently-played") => {
                fixtures.plays.clone()
            }
            _ => panic!("Unexpected external request in simulated sign-in: {method} {bare}"),
        };
        let refused = self.fixtures.ended && request["method"] == "GET";
        let code = match (refused, busy) {
            (true, _) => 401,
            (_, true) => 429,
            _ if no_artists && method == "GET" => 403,
            _ => 200,
        };
        self.send(
            "Fetch.fulfillRequest",
            json!({"requestId":id,"responseCode":code,"body":body,
            "responseHeaders":[
                {"name":"Content-Type","value":"application/json"},
                {"name":"Access-Control-Allow-Origin","value":self.site.origin},
                {"name":"Access-Control-Allow-Headers","value":"Authorization, Content-Type"},
                {"name":"Access-Control-Allow-Methods","value":"GET, POST, OPTIONS"}
            ]}),
        );
    }
}
