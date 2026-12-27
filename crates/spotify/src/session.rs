//! Sign-in with PKCE. The app never sees a password and never asks for a client secret.

use crate::{
    http::{form, get, post_form, query_value},
    turn::Queue,
};
use analytify_core::{Account, SourceError, SourceId};
use analytify_platform as platform;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use platform::Store;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};

const TOKEN: &str = "https://accounts.spotify.com/api/token";
const SCOPES: &str =
    "user-top-read user-read-recently-played playlist-read-private user-library-read";
/// Only asked for once someone saves a copy. It covers every private playlist, but Analytify only
/// creates new ones.
const SAVE_SCOPE: &str = "playlist-modify-private";
const COLLECT_SCOPES: &str = "user-top-read user-read-recently-played";
const CALLBACK: &str = "/callback";

const CLIENT: &str = "spotify.client";
const DRAFT: &str = "spotify.draft";
const PENDING: &str = "spotify.pending";
const SESSION: &str = "spotify.session";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AuthError {
    /// The ID does not look like one from the dashboard.
    InvalidId,
    /// The browser blocks storage, so the sign-in could not be continued after the return.
    Storage,
    /// The user cancelled, or the return does not belong to a sign-in started in this tab.
    Cancelled,
    Source(SourceError),
}

/// What the person is asked to allow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Access {
    Read,
    /// Reading and creating private playlists.
    ReadAndSave,
    /// Rankings and recent plays for a server that collects them. The session here stays as it is.
    Collect,
}

/// What a server needs to ask Spotify for someone. It never stays on this device.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Permit {
    pub client: String,
    pub refresh: String,
}

/// The client ID while it is being typed. Survives leaving the page for the dashboard.
pub type Draft = String;

/// What has to match when Spotify sends the user back.
#[derive(Serialize, Deserialize)]
struct PendingSignIn {
    state: String,
    verifier: String,
    client: String,
    /// Has to be the same when asking for the code and when using it.
    redirect: String,
    /// The answer is for a server and does not sign anyone in here.
    #[serde(default)]
    collects: bool,
}

impl PendingSignIn {
    fn new(client: &str, redirect: String, access: Access) -> Self {
        Self {
            state: URL_SAFE_NO_PAD.encode(platform::random_bytes()),
            verifier: URL_SAFE_NO_PAD.encode(platform::random_bytes()),
            client: client.into(),
            redirect,
            collects: access == Access::Collect,
        }
    }

    /// The part of the return address that only the answer to this sign-in has.
    fn proof(&self) -> String {
        format!("state={}", self.state)
    }
}

/// The two IDs that Spotify has for the person who signed in.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Me {
    /// Can change. The previous Analytify saved everything under it.
    pub id: String,
    /// Never changes. Spotify made it for linking accounts.
    #[serde(default)]
    account_id: Option<String>,
}

impl Me {
    /// Without the permanent ID nobody could tell later whose data it was.
    pub(crate) fn account(self) -> Result<Account, SourceError> {
        let id = self.account_id.filter(|id| !id.is_empty());
        Ok(Account {
            source: SourceId::Spotify,
            id: id.ok_or(SourceError::Unsupported)?,
            former: Some(self.id),
        })
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Session {
    client: String,
    access: String,
    refresh: String,
    /// Milliseconds since 1970.
    expires: f64,
    /// What Spotify said the person allowed. Older sessions did not write it down.
    #[serde(default)]
    scope: String,
    /// Missing in a session that an earlier version saved.
    #[serde(default)]
    me: Option<Me>,
}

impl Session {
    fn may_save(&self) -> bool {
        self.scope.split(' ').any(|scope| scope == SAVE_SCOPE)
    }

    /// Whether the token still works for a request that starts now.
    fn lasts(&self, now: f64) -> bool {
        self.expires - now > 60_000.0
    }

    /// Spotify only sends what has changed. Who is signed in stays the same.
    fn renewed(self, answer: TokenAnswer, now: f64) -> Self {
        Self {
            access: answer.access_token,
            refresh: answer.refresh_token.unwrap_or(self.refresh),
            scope: answer.scope.unwrap_or(self.scope),
            expires: now + answer.expires_in * 1000.0,
            client: self.client,
            me: self.me,
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct TokenAnswer {
    pub access_token: String,
    pub expires_in: f64,
    pub refresh_token: Option<String>,
    scope: Option<String>,
}

fn load<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_str(&platform::read(Store::Tab, key)?).ok()
}

fn save<T: Serialize>(key: &str, value: &T) -> Result<(), AuthError> {
    let text = serde_json::to_string(value).map_err(|_| AuthError::Storage)?;
    platform::write(Store::Tab, key, &text).map_err(|_| AuthError::Storage)
}

pub fn is_client_id(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The address that has to be registered in the Spotify dashboard.
pub fn redirect_address() -> String {
    platform::WayBack::registered(CALLBACK)
}

pub fn saved_client_id() -> Option<String> {
    platform::read(Store::Device, CLIENT)
}

pub fn draft() -> Draft {
    platform::read(Store::Tab, DRAFT).unwrap_or_default()
}

pub fn save_draft(text: &str) {
    let _ = platform::write(Store::Tab, DRAFT, text);
}

/// Whether this session may create private playlists.
pub fn may_save() -> bool {
    load::<Session>(SESSION).is_some_and(|session| session.may_save())
}

pub fn has_session() -> bool {
    load::<Session>(SESSION).is_some()
}

/// The answer in the address if this page load is the return from Spotify.
///
/// Read it before the router starts, because the router drops what it does not know. The one-time
/// code leaves the address right away and never reaches the browser history.
pub fn take_answer() -> Option<String> {
    let (path, query) = platform::path_and_query();
    (path == CALLBACK).then(|| {
        platform::replace_path(CALLBACK);
        query
    })
}

/// Opens Spotify's own sign-in page. An app gets the answer here once the browser is done. On the
/// website the page is gone by then and the answer arrives through `take_answer`.
pub async fn sign_in(client: &str, access: Access) -> Result<Option<String>, AuthError> {
    if !is_client_id(client) {
        return Err(AuthError::InvalidId);
    }
    let way = platform::WayBack::prepare(CALLBACK)
        .await
        .ok_or(AuthError::Storage)?;
    let pending = PendingSignIn::new(client, way.address(), access);
    save(PENDING, &pending)?;
    Ok(way
        .visit(&authorize_address(&pending, access), &pending.proof())
        .await)
}

/// What the answer to the open sign-in has to contain.
fn open_proof() -> Option<String> {
    load::<PendingSignIn>(PENDING).map(|pending| pending.proof())
}

/// Whether Spotify is being asked for a permission for the server.
pub fn asks_for_server() -> bool {
    load::<PendingSignIn>(PENDING).is_some_and(|pending| pending.collects)
}

/// Waits for the answer to a sign-in that was open when the app ended. Only apps can be started again
/// before the browser is done.
pub async fn resume_sign_in() -> Option<String> {
    platform::WayBack::resume(CALLBACK, &open_proof()?).await
}

fn authorize_address(pending: &PendingSignIn, access: Access) -> String {
    let scopes = match access {
        Access::Read => SCOPES.to_string(),
        Access::ReadAndSave => format!("{SCOPES} {SAVE_SCOPE}"),
        Access::Collect => COLLECT_SCOPES.to_string(),
    };
    let query = form(&[
        ("client_id", &pending.client),
        ("response_type", "code"),
        ("redirect_uri", &pending.redirect),
        ("state", &pending.state),
        ("scope", &scopes),
        ("code_challenge_method", "S256"),
        ("code_challenge", &challenge(&pending.verifier)),
    ]);
    format!("https://accounts.spotify.com/authorize?{query}")
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

/// The code from the return address, if it belongs to the sign-in that this tab started.
fn accepted_code<'a>(pending: &PendingSignIn, query: &'a str) -> Option<&'a str> {
    (query_value(query, "state") == Some(&pending.state))
        .then(|| query_value(query, "code"))
        .flatten()
}

fn permit(pending: PendingSignIn, answer: TokenAnswer) -> Result<Permit, AuthError> {
    let refresh = answer.refresh_token.filter(|key| !key.is_empty());
    Ok(Permit {
        client: pending.client,
        refresh: refresh.ok_or(AuthError::Source(SourceError::Unreadable))?,
    })
}

/// Finishes the sign-in with the answer from the return address. Hands out a permit if it was for the
/// server.
pub async fn finish_sign_in(answer: &str) -> Result<Option<Permit>, AuthError> {
    let pending: PendingSignIn = load(PENDING).ok_or(AuthError::Cancelled)?;
    // An answer to something else leaves this sign-in open, the browser may still be busy with it.
    if query_value(answer, "state") != Some(&pending.state) {
        return Err(AuthError::Cancelled);
    }
    platform::remove(Store::Tab, PENDING);
    let code = accepted_code(&pending, answer).ok_or(AuthError::Cancelled)?;
    let answer: TokenAnswer = post_form(
        TOKEN,
        form(&[
            ("client_id", &pending.client),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &pending.redirect),
            ("code_verifier", &pending.verifier),
        ]),
    )
    .await
    .map_err(AuthError::Source)?;
    if pending.collects {
        return permit(pending, answer).map(Some);
    }
    // A working sign-in proves the ID, so it can be kept for next time.
    let me = verify(&answer.access_token)
        .await
        .map_err(AuthError::Source)?;
    let session = Session {
        me: Some(me),
        client: pending.client.clone(),
        access: answer.access_token,
        refresh: answer.refresh_token.unwrap_or_default(),
        scope: answer.scope.unwrap_or_default(),
        expires: platform::millis() + answer.expires_in * 1000.0,
    };
    save(SESSION, &session)?;
    platform::remove(Store::Tab, DRAFT);
    let written = platform::write(Store::Device, CLIENT, &pending.client);
    written.map(|()| None).map_err(|_| AuthError::Storage)
}

async fn verify(token: &str) -> Result<Me, SourceError> {
    known(get("https://api.spotify.com/v1/me", token).await?)
}

pub(crate) fn known(me: Me) -> Result<Me, SourceError> {
    if me.id.is_empty() {
        return Err(SourceError::Denied);
    }
    Ok(me)
}

/// Who is signed in. Works offline, because the session remembers it.
pub async fn me() -> Result<Me, SourceError> {
    let session: Session = load(SESSION).ok_or(SourceError::Reconnect)?;
    match session.me {
        Some(me) => Ok(me),
        None => verify(&access_token().await?).await,
    }
}

pub async fn account() -> Result<Account, SourceError> {
    me().await?.account()
}

/// Whose answers stay on this device to show them at once. Unlike `account` this also takes the older
/// ID, because a change of it only means that everything is loaded once more.
pub async fn owner() -> Result<Account, SourceError> {
    let me = me().await?;
    let id = me.account_id.filter(|id| !id.is_empty());
    Ok(Account {
        source: SourceId::Spotify,
        id: id.unwrap_or_else(|| me.id.clone()),
        former: Some(me.id),
    })
}

/// Ends the session on this device. The client ID stays for the next sign-in.
pub fn sign_out() {
    platform::remove(Store::Tab, SESSION);
    platform::remove(Store::Tab, PENDING);
}

/// Also forgets the client ID.
pub fn forget_connection() {
    sign_out();
    platform::remove(Store::Tab, DRAFT);
    platform::remove(Store::Device, CLIENT);
}

/// A token that stays valid for at least another minute.
pub async fn access_token() -> Result<String, SourceError> {
    static RENEWING: Queue = Queue::new();
    let session: Session = load(SESSION).ok_or(SourceError::Reconnect)?;
    if session.lasts(platform::millis()) {
        return Ok(session.access);
    }
    let turn = RENEWING.turn().await;
    // The request before this one may have done it.
    let session: Session = load(SESSION).ok_or(SourceError::Reconnect)?;
    if session.lasts(platform::millis()) {
        return Ok(session.access);
    }
    // The old key is void once Spotify answers. So this goes on even if the page that asked is left.
    let answer = Arc::new(Mutex::new(None));
    let result = answer.clone();
    platform::detach(async move {
        let renewed = renew(session).await;
        *result.lock().unwrap_or_else(|broken| broken.into_inner()) = Some(renewed);
        drop(turn);
    });
    drop(RENEWING.turn().await);
    let answer = answer.lock().ok().and_then(|mut answer| answer.take());
    answer.unwrap_or(Err(SourceError::Offline))
}

async fn renew(session: Session) -> Result<String, SourceError> {
    let answer = post_form::<TokenAnswer>(
        TOKEN,
        form(&[
            ("client_id", &session.client),
            ("grant_type", "refresh_token"),
            ("refresh_token", &session.refresh),
        ]),
    )
    .await;
    // A new sign-in or a sign-out may have been faster. Never bring an old session back.
    let latest: Session = load(SESSION).ok_or(SourceError::Reconnect)?;
    if latest != session {
        return Ok(latest.access);
    }
    let renewed = session.renewed(answer?, platform::millis());
    save(SESSION, &renewed).map_err(|_| SourceError::Reconnect)?;
    Ok(renewed.access)
}

/// With `native` all tests share one device. Whoever touches the session holds this.
#[cfg(test)]
pub(crate) fn alone() -> std::sync::MutexGuard<'static, ()> {
    static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = ALONE.lock().unwrap_or_else(|broken| broken.into_inner());
    platform::remove(Store::Tab, SESSION);
    platform::remove(Store::Tab, PENDING);
    guard
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending() -> PendingSignIn {
        PendingSignIn {
            state: "right".into(),
            verifier: "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into(),
            client: "0123456789abcdef0123456789abcdef".into(),
            redirect: "https://example.org/callback".into(),
            collects: false,
        }
    }

    #[test]
    fn challenge_matches_the_example_in_rfc_7636() {
        assert_eq!(
            challenge(&pending().verifier),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn only_the_own_return_is_accepted() {
        let pending = pending();
        assert_eq!(
            accepted_code(&pending, "?code=abc&state=right"),
            Some("abc")
        );
        assert_eq!(accepted_code(&pending, "?code=abc&state=wrong"), None);
        assert_eq!(accepted_code(&pending, "?code=abc"), None);
        assert_eq!(
            accepted_code(&pending, "?error=access_denied&state=right"),
            None
        );
    }

    /// The result of something that has nothing to wait for in a test.
    fn at_once<T>(work: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(work).poll(&mut context) {
            std::task::Poll::Ready(result) => result,
            std::task::Poll::Pending => panic!("had to wait"),
        }
    }

    fn refused(answer: &str) -> Option<AuthError> {
        at_once(finish_sign_in(answer)).err()
    }

    // The next tests need the stand-in for a device. With `native` they would open a real browser.
    #[cfg(not(feature = "native"))]
    fn browser_answers(query: &str) {
        platform::write(Store::Tab, "browser.answer", query).unwrap();
    }

    #[cfg(not(feature = "native"))]
    #[test]
    fn signing_in_returns_only_its_own_answer() {
        let client = pending().client;
        assert_eq!(
            at_once(sign_in("0123", Access::Read)),
            Err(AuthError::InvalidId)
        );
        browser_answers("code=abc&state=other");
        assert_eq!(at_once(sign_in(&client, Access::Read)), Ok(None));
        let own = format!("code=abc&{}", open_proof().unwrap());
        browser_answers(&own);
        assert_eq!(at_once(sign_in(&client, Access::Read)), Ok(Some(own)));
    }

    /// Android can end the app while the browser is open.
    #[cfg(not(feature = "native"))]
    #[test]
    fn an_open_sign_in_goes_on_after_a_restart() {
        browser_answers("code=abc&state=right");
        assert_eq!(at_once(resume_sign_in()), None);
        save(PENDING, &pending()).unwrap();
        let answer = at_once(resume_sign_in());
        assert_eq!(answer.as_deref(), Some("code=abc&state=right"));
        browser_answers("code=abc&state=other");
        assert_eq!(at_once(resume_sign_in()), None);
    }

    /// Android can hand over the address of an earlier sign-in while the browser shows a new one.
    #[test]
    fn an_old_answer_leaves_the_open_sign_in_alone() {
        let _alone = alone();
        assert_eq!(open_proof(), None);
        save(PENDING, &pending()).unwrap();
        assert_eq!(refused("code=abc&state=old"), Some(AuthError::Cancelled));
        assert_eq!(open_proof().as_deref(), Some("state=right"));
        // Its own answer ends it, also when the person said no.
        let denied = "error=access_denied&state=right";
        assert_eq!(refused(denied), Some(AuthError::Cancelled));
        assert_eq!(open_proof(), None);
    }

    fn session(me: &str) -> String {
        format!(r#"{{"client": "c", "access": "a", "refresh": "r", "expires": 9e15{me}}}"#)
    }

    #[test]
    fn data_belongs_to_the_permanent_id_and_the_older_one_is_known() {
        let _alone = alone();
        let sign_in = |me: &str| {
            platform::write(Store::Tab, SESSION, &session(me)).unwrap();
            at_once(account())
        };
        let me = sign_in(r#", "me": {"id": "old", "account_id": "permanent"}"#);
        let expected = Account {
            source: SourceId::Spotify,
            id: "permanent".into(),
            former: Some("old".into()),
        };
        assert_eq!(me, Ok(expected.clone()));
        assert_eq!(at_once(owner()), Ok(expected));
        for missing in [
            r#", "me": {"id": "old"}"#,
            r#", "me": {"id": "old", "account_id": null}"#,
            r#", "me": {"id": "old", "account_id": ""}"#,
        ] {
            assert_eq!(sign_in(missing), Err(SourceError::Unsupported), "{missing}");
            assert_eq!(at_once(owner()).unwrap().id, "old");
        }
        // An update of the app must not sign anyone out, although the IDs are not known yet.
        platform::write(Store::Tab, SESSION, &session("")).unwrap();
        assert!(has_session());
        assert_eq!(at_once(access_token()), Ok("a".into()));
        platform::remove(Store::Tab, SESSION);
        assert_eq!(at_once(account()), Err(SourceError::Reconnect));
    }

    /// Without a device nothing answers, like without a connection. With `native` this would really
    /// ask Spotify.
    #[cfg(not(feature = "native"))]
    #[test]
    fn a_failed_renewal_keeps_the_session_and_can_be_repeated() {
        let _alone = alone();
        let old = r#"{"client": "c", "access": "a", "refresh": "r", "expires": 0.0}"#;
        platform::write(Store::Tab, SESSION, old).unwrap();
        for _ in 0..2 {
            assert_eq!(at_once(access_token()), Err(SourceError::Offline));
            assert!(has_session());
        }
        platform::remove(Store::Tab, SESSION);
    }

    #[test]
    fn a_profile_without_an_id_is_refused() {
        let me = |id: &str| Me {
            id: id.into(),
            account_id: Some("permanent".into()),
        };
        assert_eq!(known(me("")).err(), Some(SourceError::Denied));
        assert!(known(me("old")).is_ok());
    }

    #[test]
    fn the_address_never_contains_the_verifier() {
        let address = authorize_address(&pending(), Access::Read);
        assert!(address.contains("code_challenge_method=S256"));
        assert!(address.contains("redirect_uri=https%3A%2F%2Fexample.org%2Fcallback"));
        assert!(!address.contains(&pending().verifier));
    }

    #[test]
    fn saving_is_only_asked_for_when_it_is_needed() {
        let asks = |access| authorize_address(&pending(), access).contains("playlist-modify");
        assert!(!asks(Access::Read));
        assert!(asks(Access::ReadAndSave));
        // The public ones are never part of it.
        let address = authorize_address(&pending(), Access::ReadAndSave);
        assert!(address.contains("playlist-read-private"));
        assert!(!address.contains("playlist-modify-public"));
    }

    #[test]
    fn a_server_only_gets_what_it_needs_and_nobody_is_signed_in_by_it() {
        let _alone = alone();
        let collects = |access| PendingSignIn::new("client", "address".into(), access).collects;
        assert!(collects(Access::Collect));
        assert!(!collects(Access::Read) && !collects(Access::ReadAndSave));
        let address = authorize_address(&pending(), Access::Collect);
        assert!(address.contains("scope=user-top-read%20user-read-recently-played&"));
        let answer = |refresh: serde_json::Value| {
            let answer = serde_json::json!(
                {"access_token": "a", "expires_in": 3600, "refresh_token": refresh}
            );
            permit(pending(), serde_json::from_value(answer).unwrap())
        };
        let given = answer("r".into()).ok().unwrap();
        assert_eq!((given.client, &*given.refresh), (pending().client, "r"));
        let unusable = Some(AuthError::Source(SourceError::Unreadable));
        assert_eq!(answer("".into()).err(), unusable);
        assert_eq!(answer(serde_json::Value::Null).err(), unusable);
        assert!(!has_session());
    }

    #[test]
    fn an_open_question_knows_whether_it_is_for_the_server() {
        let _alone = alone();
        assert!(!asks_for_server());
        save(PENDING, &pending()).unwrap();
        assert!(!asks_for_server());
        let collects = true;
        save(
            PENDING,
            &PendingSignIn {
                collects,
                ..pending()
            },
        )
        .unwrap();
        assert!(asks_for_server());
        // Written before the server existed.
        let old = r#"{"state": "s", "verifier": "v", "client": "c", "redirect": "r"}"#;
        platform::write(Store::Tab, PENDING, old).unwrap();
        assert!(!asks_for_server() && open_proof().is_some());
        platform::remove(Store::Tab, PENDING);
    }

    #[test]
    fn a_renewed_session_keeps_what_spotify_does_not_repeat() {
        let me = r#", "me": {"id": "old", "account_id": "permanent"}, "scope": "one two""#;
        let session: Session = serde_json::from_str(&session(me)).unwrap();
        let renew = |answer| {
            let answer = serde_json::from_value(answer).unwrap();
            session.clone().renewed(answer, 1000.0)
        };
        let short = renew(serde_json::json!({"access_token": "b", "expires_in": 3600}));
        assert!(short.me == session.me && short.me.is_some());
        assert_eq!((&*short.scope, &*short.refresh), ("one two", "r"));
        assert_eq!((&*short.access, &*short.client), ("b", "c"));
        assert_eq!(short.expires, 3_601_000.0);
        assert!(short.lasts(3_540_999.0));
        assert!(!short.lasts(3_541_000.0));
        let full = renew(serde_json::json!(
            {"access_token": "b", "expires_in": 1, "refresh_token": "s", "scope": "one"}
        ));
        assert!(full.me == session.me);
        assert_eq!((&*full.scope, &*full.refresh), ("one", "s"));
    }

    #[test]
    fn a_session_may_save_only_after_spotify_said_so() {
        let _alone = alone();
        assert!(!may_save());
        let mut session = serde_json::json!(
            {"client": "", "access": "a", "refresh": "r", "expires": 0.0}
        );
        let mut may = |scope: Option<&str>| {
            if let Some(scope) = scope {
                session["scope"] = scope.into();
            }
            save(SESSION, &session).unwrap();
            may_save()
        };
        // Written before the app could save anything.
        assert!(!may(None));
        assert!(!may(Some(SCOPES)));
        assert!(!may(Some("playlist-modify-private-x")));
        assert!(may(Some("user-top-read playlist-modify-private")));
        assert!(has_session());
    }

    #[test]
    fn client_ids_are_checked_before_leaving() {
        assert!(is_client_id(&pending().client));
        assert!(!is_client_id("0123"));
        assert!(!is_client_id("zz23456789abcdef0123456789abcdef"));
    }
}
