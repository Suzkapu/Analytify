use crate::{
    Board, House, Office,
    office::{chance, now},
};
use analytify_core::{Moment, Track};
use analytify_members::{Problem, Secret};
use analytify_rounds::Rejection;
use analytify_scrobbler::{token, validated};
use axum::{
    Json, Router,
    extract::{Path, Request, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use chrono::{Local, Offset, TimeZone};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{io, rc::Rc};
use tokio::net::TcpListener;

/// Browsers only accept this name with `Secure` and for this very address.
const COOKIE: &str = "__Host-session";
/// A year in seconds, as long as a session lasts.
const YEAR: u32 = 31_536_000;

/// Answers requests until the process ends.
pub async fn serve(listener: TcpListener, office: Office) -> io::Result<()> {
    axum::serve(listener, routes(office)).await
}

fn routes(office: Office) -> Router {
    let app = Router::new()
        .route("/me", get(me))
        .route("/join", post(join))
        .route("/sign-out", post(sign_out))
        .route("/invitations", post(invite))
        // The link is in the body, so that it never stands in a list of visited addresses.
        .route("/invitations/look", post(look))
        .route("/members", get(members))
        .route("/members/{id}", delete(remove))
        .route("/scrobbler-key", post(new_key).delete(remove_key))
        .route("/league", get(league))
        .route("/league/picks", post(pick))
        .layer(middleware::from_fn(only_json));
    let scrobbler = Router::new()
        .route("/submit-listens", post(submit).options(preflight))
        .route("/validate-token", get(validate).options(preflight))
        .layer(middleware::from_fn(from_anywhere));
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest("/api/v1", app)
        .nest("/1", scrobbler)
        .layer(middleware::from_fn(never_kept))
        .with_state(office)
}

fn error(code: StatusCode, name: &str) -> Response {
    (code, Json(json!({ "error": name }))).into_response()
}

/// Another page can make a browser send a form, but not JSON.
async fn only_json(request: Request, next: Next) -> Response {
    let kind = request.headers().get(header::CONTENT_TYPE);
    let json = kind.is_some_and(|kind| kind == "application/json");
    if request.method() == Method::GET || json {
        next.run(request).await
    } else {
        error(StatusCode::UNSUPPORTED_MEDIA_TYPE, "not-json")
    }
}

/// A scrobbler in the browser asks on behalf of any page. It proves itself with its key and never
/// with a cookie, so that is safe.
async fn from_anywhere(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let anyone = HeaderValue::from_static("*");
    let headers = response.headers_mut();
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, anyone);
    response
}

async fn never_kept(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let never = HeaderValue::from_static("no-store");
    response.headers_mut().insert(header::CACHE_CONTROL, never);
    response
}

/// What the app gets when something does not work.
struct Refusal(Problem);

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let (code, name) = match self.0 {
            Problem::SignedOut => (StatusCode::UNAUTHORIZED, "signed-out"),
            Problem::NotAllowed => (StatusCode::FORBIDDEN, "not-allowed"),
            Problem::Unknown => (StatusCode::NOT_FOUND, "unknown"),
            Problem::Expired => (StatusCode::GONE, "expired"),
            Problem::Used => (StatusCode::GONE, "used"),
            Problem::BadName => (StatusCode::UNPROCESSABLE_ENTITY, "bad-name"),
            Problem::NameTaken => (StatusCode::CONFLICT, "name-taken"),
            Problem::Storage(_) => (StatusCode::SERVICE_UNAVAILABLE, "try-later"),
        };
        error(code, name)
    }
}

/// Does something with the house and turns every problem into an answer.
async fn ask<T, F>(
    office: &Office,
    work: impl FnOnce(Rc<House>) -> F + Send + 'static,
) -> Result<T, Refusal>
where
    T: Send + 'static,
    F: Future<Output = Result<T, Problem>> + 'static,
{
    let gone = Err(Problem::Storage(analytify_storage::StoreError::Blocked));
    office.ask(work).await.unwrap_or(gone).map_err(Refusal)
}

fn session(headers: &HeaderMap) -> String {
    let cookies = headers.get_all(header::COOKIE).iter();
    let mut pairs = cookies
        .filter_map(|cookies| cookies.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|pair| pair.trim().split_once('='));
    let ours = pairs.find(|(name, _)| *name == COOKIE);
    ours.map(|(_, value)| value.into()).unwrap_or_default()
}

fn cookie(session: &str, seconds: u32) -> [(header::HeaderName, String); 1] {
    let rules = format!("Path=/; Secure; HttpOnly; SameSite=Strict; Max-Age={seconds}");
    [(header::SET_COOKIE, format!("{COOKIE}={session}; {rules}"))]
}

type Answer = Result<Response, Refusal>;
type Body<T> = Result<Json<T>, JsonRejection>;

fn unreadable() -> Answer {
    Ok(error(StatusCode::BAD_REQUEST, "unreadable"))
}

fn done() -> Json<Value> {
    Json(json!({}))
}

async fn me(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let session = session(&headers);
    let own = session.clone();
    let body = ask(&office, |house| async move {
        let (member, plays) = house.me(&own, now()).await?;
        Ok(json!({
            "id": member.id,
            "name": member.name,
            "owner": member.owner,
            "scrobbler": member.scrobbler,
            "plays": plays.len(),
            "last_play_ms": plays.first().map(|play| play.at.utc_ms),
        }))
    });
    Ok((cookie(&session, YEAR), Json(body.await?)).into_response())
}

#[derive(Deserialize)]
struct Link {
    invitation: String,
}

async fn look(State(office): State<Office>, body: Body<Link>) -> Answer {
    let Ok(Json(link)) = body else {
        return unreadable();
    };
    let found = ask(&office, |house| async move {
        house.club.invitation(&link.invitation, now()).await
    });
    let found = found.await?;
    let body = json!({ "from": found.from, "renews": found.renews });
    Ok(Json(body).into_response())
}

#[derive(Deserialize)]
struct Join {
    invitation: String,
    name: String,
}

async fn join(State(office): State<Office>, body: Body<Join>) -> Answer {
    let Ok(Json(join)) = body else {
        return unreadable();
    };
    let session = ask(&office, |house| async move {
        let (session, id) = (Secret::new(chance()), Secret::new(chance()));
        let Join { invitation, name } = join;
        let club = &house.club;
        club.join(&invitation, &name, session, id, now()).await
    });
    Ok((cookie(&session.await?.text, YEAR), done()).into_response())
}

async fn sign_out(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let session = session(&headers);
    ask(&office, |house| async move {
        house.club.sign_out(&session).await
    })
    .await?;
    Ok((cookie("", 0), done()).into_response())
}

#[derive(Deserialize)]
struct Invite {
    /// The member who needs a new session. Otherwise someone new may join.
    member: Option<String>,
}

async fn invite(State(office): State<Office>, headers: HeaderMap, body: Body<Invite>) -> Answer {
    let Ok(Json(invite)) = body else {
        return unreadable();
    };
    let session = session(&headers);
    let link = ask(&office, |house| async move {
        let member = invite.member.as_deref();
        house.club.invite(&session, member, chance(), now()).await
    });
    Ok(Json(json!({ "invitation": link.await?.text })).into_response())
}

async fn members(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let session = session(&headers);
    let members = ask(&office, |house| async move {
        house.club.members(&session, now()).await
    });
    let members = members.await?.into_iter();
    let members = members.map(|m| json!({ "id": m.id, "name": m.name, "owner": m.owner }));
    Ok(Json(members.collect::<Vec<_>>()).into_response())
}

async fn remove(
    State(office): State<Office>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Answer {
    let session = session(&headers);
    ask(&office, |house| async move {
        house.remove(&session, &id, now()).await
    })
    .await?;
    Ok(done().into_response())
}

async fn new_key(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let session = session(&headers);
    let key = ask(&office, |house| async move {
        house.club.new_key(&session, chance(), now()).await
    });
    Ok(Json(json!({ "key": key.await?.text })).into_response())
}

async fn remove_key(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let session = session(&headers);
    ask(&office, |house| async move {
        house.club.remove_key(&session, now()).await
    })
    .await?;
    Ok(done().into_response())
}

/// The offset of the clock on the wall where the server stands.
fn offset(utc_ms: i64) -> i16 {
    let at = Local.timestamp_millis_opt(utc_ms).single();
    let seconds = at.map_or(0, |at| at.offset().fix().local_minus_utc());
    (seconds / 60) as i16
}

/// The time on the clock of the server.
fn here() -> Moment {
    let now = now();
    Moment::from_utc(now, offset(now))
}

fn song(track: &Track) -> Value {
    let artists = track.artists.iter();
    let artists = artists.map(|artist| json!({ "id": artist.id, "name": artist.name }));
    json!({
        "id": track.id,
        "title": track.title,
        "artists": artists.collect::<Vec<_>>(),
        "album": track.album.title,
    })
}

fn problem(rejection: Rejection) -> Value {
    match rejection {
        Rejection::TooHigh => json!({ "reason": "too-high" }),
        Rejection::TooKnown {
            missing_from,
            needed,
        } => json!({ "reason": "too-known", "missing_from": missing_from, "needed": needed }),
        Rejection::Unproven { without_ranking } => {
            json!({ "reason": "unproven", "without_ranking": without_ranking })
        }
    }
}

/// Members are named by their place in the list.
fn describe(board: &Board, now: Moment) -> Value {
    let Board { league, songs } = board;
    let members = league.members.iter().map(|member| {
        json!({
            "name": member.name,
            "me": member.is_me,
            "owner": member.id == league.owner,
            "points": member.earlier_points,
        })
    });
    let picks = league.picks.iter().map(|pick| {
        json!({
            "member": pick.member,
            "date": pick.date.to_string(),
            "song": song(&pick.track),
        })
    });
    let lists = league.lists.iter().map(|((member, date), list)| {
        json!({
            "member": member,
            "date": date.to_string(),
            "size": list.size,
            "ranks": list.ranks,
        })
    });
    let songs = songs.iter().map(
        |(track, verdict)| json!({ "song": song(track), "problem": verdict.err().map(problem) }),
    );
    json!({
        "name": league.name,
        "zone": league.zone,
        "today": now.date.to_string(),
        "members": members.collect::<Vec<_>>(),
        "picks": picks.collect::<Vec<_>>(),
        "lists": lists.collect::<Vec<_>>(),
        "songs": songs.collect::<Vec<_>>(),
    })
}

async fn league(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let session = session(&headers);
    let league = ask(&office, |house| async move {
        let now = here();
        Ok(describe(&house.league(&session, now).await?, now))
    });
    Ok(Json(league.await?).into_response())
}

#[derive(Deserialize)]
struct Picked {
    song: String,
}

async fn pick(State(office): State<Office>, headers: HeaderMap, body: Body<Picked>) -> Answer {
    let Ok(Json(picked)) = body else {
        return unreadable();
    };
    let session = session(&headers);
    let allowed = ask(&office, |house| async move {
        house.pick(&session, &picked.song, here()).await
    });
    if allowed.await? {
        Ok(done().into_response())
    } else {
        Ok(error(StatusCode::CONFLICT, "not-possible"))
    }
}

fn key(headers: &HeaderMap) -> String {
    let header = headers.get(header::AUTHORIZATION);
    let header = header.and_then(|header| header.to_str().ok());
    header.and_then(token).unwrap_or_default().into()
}

/// What a scrobbler understands.
fn plain((code, text): (u16, String)) -> Response {
    let code = StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (code, [(header::CONTENT_TYPE, "application/json")], text).into_response()
}

async fn submit(State(office): State<Office>, headers: HeaderMap, body: String) -> Answer {
    let key = key(&headers);
    let answer = ask(&office, |house| async move {
        Ok(house.receive(&key, &body, now(), offset).await)
    });
    Ok(plain(answer.await?))
}

async fn validate(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let key = key(&headers);
    let member = ask(
        &office,
        |house| async move { house.club.by_key(&key).await },
    );
    let name = member.await?.map(|member| member.name);
    Ok(plain(validated(name.as_deref())))
}

/// Browsers ask this before a page may send something with a key.
async fn preflight() -> Response {
    let allowed = [
        (header::ACCESS_CONTROL_ALLOW_METHODS, "GET, POST"),
        (
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            "authorization, content-type",
        ),
    ];
    (StatusCode::NO_CONTENT, allowed).into_response()
}
