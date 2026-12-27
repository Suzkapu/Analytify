//! Reads for someone who is not there. The server uses it with a permission of its own, because
//! Spotify's key for renewing one works only once, and two places with the same key would sign each
//! other out.

use crate::{
    convert::{self, Page},
    http::{PATIENCE, api_error_for, error_for, form, patiently_with, wire},
    session::{Me, TokenAnswer, known},
    source::ranking_from,
};
use analytify_core::{
    Account, Artist, Capabilities, Date, Moment, MusicSource, Pending, Period, PlayLog, Playlist,
    PlaylistSong, Ranking, Retention, SourceError, StorageRules, Track, ready,
};
use reqwest::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{cell::RefCell, fmt, pin::Pin, rc::Rc, sync::OnceLock};

/// Where Spotify is.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Addresses {
    api: String,
    accounts: String,
}

impl Default for Addresses {
    fn default() -> Self {
        Self {
            api: "https://api.spotify.com".into(),
            accounts: "https://accounts.spotify.com".into(),
        }
    }
}

impl Addresses {
    /// A stand-in for tests, such as `http://127.0.0.1:8000`. Keys never go unencrypted to anywhere
    /// else.
    pub fn on_this_computer(address: &str) -> Option<Self> {
        let port = address.strip_prefix("http://127.0.0.1:")?;
        port.parse::<u16>().ok()?;
        Some(Self {
            api: address.into(),
            accounts: address.into(),
        })
    }
}

/// The time where the server stands.
#[derive(Clone, Copy)]
pub struct Clock {
    pub now: fn() -> Moment,
    /// Turns a timestamp such as `2026-05-14T10:00:00Z` into the local day and time.
    pub local: fn(&str) -> Option<Moment>,
}

/// The permission to read while nobody is there.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub client: String,
    pub refresh: String,
    #[serde(default)]
    pub access: String,
    #[serde(default)]
    pub expires_ms: i64,
}

impl Grant {
    pub fn new(client: String, refresh: String) -> Self {
        Self {
            client,
            refresh,
            access: String::new(),
            expires_ms: 0,
        }
    }
}

impl fmt::Debug for Grant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grant").finish_non_exhaustive()
    }
}

/// Saves a new grant before the first question that uses it.
pub type Keep = Rc<dyn Fn(Grant) -> Pin<Box<dyn Future<Output = ()>>>>;

/// The current lists and plays of whoever gave the permission. Asks one thing after the other.
#[derive(Clone)]
pub struct Unattended(Rc<Inner>);

struct Inner {
    addresses: Addresses,
    clock: Clock,
    grant: RefCell<Grant>,
    /// Hears about every new key, because the one before is void from then on.
    keep: Keep,
}

fn client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        let client = Client::builder().timeout(PATIENCE).build();
        client.expect("the certificates are part of the program")
    })
}

async fn get<T: DeserializeOwned>(url: &str, token: &str) -> Result<T, SourceError> {
    let ask = async || wire::read(client().get(url).bearer_auth(token), api_error_for).await;
    patiently_with(ask, tokio::time::sleep, || true).await
}

/// Who a key belongs to.
pub async fn whose(addresses: &Addresses, access: &str) -> Result<Account, SourceError> {
    let me: Me = get(&format!("{}/v1/me", addresses.api), access).await?;
    known(me)?.account()
}

impl Inner {
    async fn access(&self) -> Result<String, SourceError> {
        let grant = self.grant.borrow().clone();
        let now = (self.clock.now)().utc_ms;
        if grant.expires_ms - now > 60_000 {
            return Ok(grant.access);
        }
        let url = format!("{}/api/token", self.addresses.accounts);
        let body = form(&[
            ("client_id", &grant.client),
            ("grant_type", "refresh_token"),
            ("refresh_token", &grant.refresh),
        ]);
        let request = client().post(url).body(body);
        let request = request.header("Content-Type", "application/x-www-form-urlencoded");
        let answer: TokenAnswer = wire::read(request, error_for).await?;
        let renewed = Grant {
            access: answer.access_token,
            refresh: answer.refresh_token.unwrap_or(grant.refresh),
            expires_ms: now + (answer.expires_in * 1000.0) as i64,
            client: grant.client,
        };
        (self.keep)(renewed.clone()).await;
        let access = renewed.access.clone();
        *self.grant.borrow_mut() = renewed;
        Ok(access)
    }

    async fn read<T: DeserializeOwned>(&self, url: &str) -> Result<T, SourceError> {
        get(url, &self.access().await?).await
    }
}

impl Unattended {
    pub fn new(addresses: Addresses, clock: Clock, grant: Grant, keep: Keep) -> Self {
        Self(Rc::new(Inner {
            addresses,
            clock,
            grant: RefCell::new(grant),
            keep,
        }))
    }

    fn ranking<T: DeserializeOwned + 'static, U: 'static>(
        &self,
        kind: &'static str,
        period: Period,
        date: Date,
        convert: fn(T) -> U,
    ) -> Pending<Ranking<U>> {
        if date != self.today() {
            return ready(Err(SourceError::Unsupported));
        }
        let inner = self.0.clone();
        Box::pin(async move {
            let read = async |url: &str| inner.read::<Page<T>>(url).await;
            let host = &inner.addresses.api;
            ranking_from(host, kind, period, convert, inner.clock.now, read).await
        })
    }
}

impl MusicSource for Unattended {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            history: true,
            // Whoever gives this permission is asked about keeping the results as well.
            storage: StorageRules {
                song_rankings: Retention::Unlimited,
                artist_rankings: Retention::Unlimited,
                plays: Retention::Unlimited,
                playlists: Retention::Denied,
            },
            ..Default::default()
        }
    }

    fn account(&self) -> Pending<Account> {
        let inner = self.0.clone();
        Box::pin(async move { whose(&inner.addresses, &inner.access().await?).await })
    }

    fn today(&self) -> Date {
        (self.0.clock.now)().date
    }

    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        vec![self.today()]
    }

    fn top_songs(&self, period: Period, date: Date) -> Pending<Ranking<Track>> {
        self.ranking("tracks", period, date, convert::track)
    }

    fn top_artists(&self, period: Period, date: Date) -> Pending<Ranking<Artist>> {
        self.ranking("artists", period, date, convert::artist)
    }

    fn plays(&self) -> Pending<PlayLog> {
        let inner = self.0.clone();
        Box::pin(async move {
            let host = &inner.addresses.api;
            let url = format!("{host}/v1/me/player/recently-played?limit=50");
            let page: Page<convert::PlayJson> = inner.read(&url).await?;
            let now = (inner.clock.now)();
            let batch = now.utc_ms.to_string();
            Ok(convert::play_log(
                page.items,
                &batch,
                now,
                inner.clock.local,
            ))
        })
    }

    fn playlists(&self) -> Pending<Vec<Playlist>> {
        ready(Err(SourceError::Unsupported))
    }

    fn playlist_songs(&self, _: &str) -> Pending<Vec<PlaylistSong>> {
        ready(Err(SourceError::Unsupported))
    }
}
