use crate::{House, Office, Problem, Wish};
use analytify_core::SourceError;
use analytify_storage::StoreError;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Request, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{io, rc::Rc};
use tokio::net::TcpListener;

/// Far more than anyone hears in a month.
const LARGEST: usize = 16 * 1024 * 1024;

/// Answers requests until the process ends.
pub async fn serve(listener: TcpListener, office: Office) -> io::Result<()> {
    axum::serve(listener, routes(office)).await
}

fn routes(office: Office) -> Router {
    let app = Router::new()
        .route("/devices", post(connect))
        .route("/device", delete(disconnect))
        .route("/status", get(status))
        .route("/marks", get(marks))
        .route("/parts/{generation}/{part}", post(exchange))
        .route("/collecting", put(start).delete(stop))
        .route("/data", delete(erase))
        .route("/friends", get(circle).post(befriend))
        .layer(DefaultBodyLimit::max(LARGEST))
        .layer(middleware::from_fn(only_json));
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest("/api/v1", app)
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

async fn never_kept(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let never = HeaderValue::from_static("no-store");
    response.headers_mut().insert(header::CACHE_CONTROL, never);
    response
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let (code, name) = match self {
            Self::SignedOut => (StatusCode::UNAUTHORIZED, "signed-out"),
            Self::StartedOver => (StatusCode::CONFLICT, "started-over"),
            Self::Full => (StatusCode::INSUFFICIENT_STORAGE, "full"),
            Self::SwitchedOff => (StatusCode::NOT_FOUND, "switched-off"),
            Self::Friends(name) => (StatusCode::CONFLICT, name),
            Self::Unreadable => (StatusCode::BAD_REQUEST, "unreadable"),
            Self::Source(SourceError::Reconnect) => (StatusCode::FORBIDDEN, "reconnect"),
            Self::Source(SourceError::Denied) => (StatusCode::FORBIDDEN, "denied"),
            Self::Storage(StoreError::OtherAccount) => (StatusCode::FORBIDDEN, "other-account"),
            Self::Source(_) | Self::Storage(_) => (StatusCode::SERVICE_UNAVAILABLE, "try-later"),
        };
        error(code, name)
    }
}

/// Does something with the house for the device that shows this key.
async fn ask<T, F>(
    office: &Office,
    headers: &HeaderMap,
    work: impl FnOnce(Rc<House>, String) -> F + Send + 'static,
) -> Result<T, Problem>
where
    T: Send + 'static,
    F: Future<Output = Result<T, Problem>> + 'static,
{
    let header = headers.get(header::AUTHORIZATION);
    let header = header.and_then(|header| header.to_str().ok());
    let key = header.and_then(|header| header.strip_prefix("Bearer "));
    let key = key.unwrap_or_default().to_string();
    let answer = office.ask(move |house| work(house, key)).await;
    answer.unwrap_or(Err(Problem::Storage(StoreError::Blocked)))
}

type Answer = Result<Json<Value>, Problem>;

fn done(_: ()) -> Json<Value> {
    Json(json!({}))
}

#[derive(Deserialize)]
struct Access {
    access: String,
}

async fn connect(
    State(office): State<Office>,
    headers: HeaderMap,
    body: Result<Json<Access>, JsonRejection>,
) -> Answer {
    let Json(body) = body.map_err(|_| Problem::Unreadable)?;
    let secret = ask(&office, &headers, |house, _| async move {
        house.connect(body.access).await
    });
    Ok(Json(json!({ "key": secret.await?.text })))
}

async fn disconnect(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let work = |house: Rc<House>, key: String| async move { house.disconnect(&key).await };
    ask(&office, &headers, work).await.map(done)
}

async fn status(State(office): State<Office>, headers: HeaderMap) -> Response {
    let work = |house: Rc<House>, key: String| async move { house.status(&key).await };
    ask(&office, &headers, work).await.map(Json).into_response()
}

async fn marks(State(office): State<Office>, headers: HeaderMap) -> Response {
    let work = |house: Rc<House>, key: String| async move { house.centre(&key).await };
    ask(&office, &headers, work).await.map(Json).into_response()
}

async fn exchange(
    State(office): State<Office>,
    headers: HeaderMap,
    Path((generation, part)): Path<(String, String)>,
    sent: String,
) -> Response {
    let answer = ask(&office, &headers, |house, key| async move {
        let sent = Some(sent.as_str()).filter(|sent| !sent.is_empty());
        house.exchange(&key, &generation, &part, sent).await
    });
    let kind = [(header::CONTENT_TYPE, "application/json")];
    answer.await.map(|text| (kind, text)).into_response()
}

async fn start(State(office): State<Office>, headers: HeaderMap, grant: String) -> Answer {
    let started = ask(&office, &headers, |house, key| async move {
        house.start_collecting(&key, grant).await
    });
    started.await.map(done)
}

async fn stop(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let work = |house: Rc<House>, key: String| async move { house.stop_collecting(&key).await };
    ask(&office, &headers, work).await.map(done)
}

async fn erase(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let work = |house: Rc<House>, key: String| async move { house.delete(&key).await };
    ask(&office, &headers, work).await.map(done)
}

async fn circle(State(office): State<Office>, headers: HeaderMap) -> Answer {
    let work = |house: Rc<House>, key: String| async move { house.circle(&key).await };
    ask(&office, &headers, work).await.map(Json)
}

async fn befriend(
    State(office): State<Office>,
    headers: HeaderMap,
    body: Result<Json<Wish>, JsonRejection>,
) -> Answer {
    let Json(wish) = body.map_err(|_| Problem::Unreadable)?;
    let answer = ask(&office, &headers, |house, key| async move {
        house.befriend(&key, wish).await
    });
    answer.await.map(Json)
}
