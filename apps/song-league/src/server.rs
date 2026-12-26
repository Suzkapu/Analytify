//! Questions to the server of the league. It stands behind the same address as this page, so the
//! browser sends the session on its own and no script ever sees it.

use analytify_ui::Language;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Get,
    Post,
    Delete,
}

pub type Pending<T> = Pin<Box<dyn Future<Output = Result<T, Fault>>>>;

pub trait Server {
    /// `path` follows `/api/v1`.
    fn ask(&self, way: Way, path: &str, body: Value) -> Pending<Value>;
}

/// Why something did not work.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    Offline,
    SignedOut,
    NotAllowed,
    Unknown,
    Expired,
    Used,
    BadName,
    NameTaken,
    TryLater,
}

impl Fault {
    /// Reads a refusal of the server.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn from_answer(body: &str) -> Self {
        let body: Value = serde_json::from_str(body).unwrap_or_default();
        match body["error"].as_str().unwrap_or_default() {
            "signed-out" => Self::SignedOut,
            "not-allowed" => Self::NotAllowed,
            "unknown" => Self::Unknown,
            "expired" => Self::Expired,
            "used" => Self::Used,
            "bad-name" => Self::BadName,
            "name-taken" => Self::NameTaken,
            _ => Self::TryLater,
        }
    }

    /// Whether the same question can work a moment later.
    pub fn may_pass(self) -> bool {
        matches!(self, Self::Offline | Self::TryLater)
    }

    /// A title and what to do about it.
    pub fn explain(self, l: Language) -> (&'static str, &'static str) {
        let ask = l.t(
            "Bitte die Person, die dich eingeladen hat, um einen neuen Link.",
            "Ask the person who invited you for a new link.",
        );
        match self {
            Self::Offline => (
                l.t("Keine Verbindung", "No connection"),
                l.t("Prüfe deine Internetverbindung.", "Check your internet connection."),
            ),
            Self::SignedOut => (
                l.t("Du bist hier nicht angemeldet", "You are not signed in here"),
                l.t(
                    "Öffne deinen Einladungslink auf diesem Gerät. Hast du dein altes Gerät nicht mehr, bitte um einen neuen Link.",
                    "Open your invitation link on this device. If you no longer have your old device, ask for a new link.",
                ),
            ),
            Self::NotAllowed => (
                l.t("Das darfst du nicht", "You can’t do that"),
                l.t(
                    "Das kann nur, wer die Liga verwaltet.",
                    "Only the person who runs the league can.",
                ),
            ),
            Self::Unknown => (
                l.t("Der Link ist nicht vollständig", "The link is incomplete"),
                l.t(
                    "Öffne den ganzen Einladungslink. Funktioniert er trotzdem nicht, bitte um einen neuen.",
                    "Open the whole invitation link. If it still doesn’t work, ask for a new one.",
                ),
            ),
            Self::Expired => (l.t("Der Link ist abgelaufen", "The link has expired"), ask),
            Self::Used => (
                l.t("Der Link wurde schon benutzt", "The link was already used"),
                ask,
            ),
            Self::BadName => (
                l.t("Der Name geht nicht", "This name doesn’t work"),
                l.t(
                    "Nimm 1 bis 40 sichtbare Zeichen.",
                    "Use 1 to 40 visible characters.",
                ),
            ),
            Self::NameTaken => (
                l.t("Der Name ist vergeben", "The name is taken"),
                l.t(
                    "In der Liga heißt schon jemand so.",
                    "Someone in the league already uses it.",
                ),
            ),
            Self::TryLater => (
                l.t("Das hat nicht geklappt", "That didn’t work"),
                l.t(
                    "Der Fehler liegt nicht bei dir. Später noch einmal versuchen.",
                    "It is not your fault. Try again later.",
                ),
            ),
        }
    }
}

/// What a link is for.
#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Offer {
    /// Empty if the link was made on the server itself.
    pub from: String,
    /// The member who only signs in on another device.
    pub renews: Option<String>,
}

#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Me {
    pub id: String,
    pub name: String,
    pub owner: bool,
    pub scrobbler: bool,
    pub plays: usize,
    pub last_play_ms: Option<i64>,
}

#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub owner: bool,
}

thread_local! {
    static SERVER: RefCell<Rc<dyn Server>> = RefCell::new(Rc::new(web::Web));
}

/// Tests bring their own.
#[cfg(test)]
pub fn replace_server(server: Rc<dyn Server>) {
    SERVER.set(server);
}

async fn ask<T: DeserializeOwned>(way: Way, path: &str, body: Value) -> Result<T, Fault> {
    let answer = SERVER.with_borrow(|server| server.ask(way, path, body));
    serde_json::from_value(answer.await?).map_err(|_| Fault::TryLater)
}

/// For answers that only say that it worked.
async fn tell(way: Way, path: &str, body: Value) -> Result<(), Fault> {
    ask::<Value>(way, path, body).await.map(|_| ())
}

pub async fn look(link: &str) -> Result<Offer, Fault> {
    let body = json!({ "invitation": link });
    ask(Way::Post, "/invitations/look", body).await
}

pub async fn join(link: &str, name: &str) -> Result<(), Fault> {
    let body = json!({ "invitation": link, "name": name });
    tell(Way::Post, "/join", body).await
}

pub async fn me() -> Result<Me, Fault> {
    ask(Way::Get, "/me", Value::Null).await
}

pub async fn sign_out() -> Result<(), Fault> {
    tell(Way::Post, "/sign-out", json!({})).await
}

pub async fn members() -> Result<Vec<Person>, Fault> {
    ask(Way::Get, "/members", Value::Null).await
}

/// A link for someone new, or for a member who lost their device.
pub async fn invite(member: Option<&str>) -> Result<String, Fault> {
    #[derive(Deserialize)]
    struct Made {
        invitation: String,
    }
    let body = json!({ "member": member });
    let made: Made = ask(Way::Post, "/invitations", body).await?;
    Ok(made.invitation)
}

pub async fn remove(member: &str) -> Result<(), Fault> {
    tell(Way::Delete, &format!("/members/{member}"), json!({})).await
}

pub async fn new_key() -> Result<String, Fault> {
    #[derive(Deserialize)]
    struct Made {
        key: String,
    }
    let made: Made = ask(Way::Post, "/scrobbler-key", json!({})).await?;
    Ok(made.key)
}

pub async fn remove_key() -> Result<(), Fault> {
    tell(Way::Delete, "/scrobbler-key", json!({})).await
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use gloo_net::http::Request;

    pub struct Web;

    impl Server for Web {
        fn ask(&self, way: Way, path: &str, body: Value) -> Pending<Value> {
            let path = format!("/api/v1{path}");
            Box::pin(async move {
                let request = match way {
                    Way::Get => Request::get(&path).build(),
                    Way::Post => Request::post(&path).json(&body),
                    Way::Delete => Request::delete(&path).json(&body),
                };
                let request = request.map_err(|_| Fault::TryLater)?;
                let answer = request.send().await.map_err(|_| Fault::Offline)?;
                let text = answer.text().await.map_err(|_| Fault::Offline)?;
                if !answer.ok() {
                    return Err(Fault::from_answer(&text));
                }
                serde_json::from_str(&text).map_err(|_| Fault::TryLater)
            })
        }
    }
}

/// Without a browser there is nobody to ask.
#[cfg(not(target_arch = "wasm32"))]
mod web {
    use super::*;

    pub struct Web;

    impl Server for Web {
        fn ask(&self, _: Way, _: &str, _: Value) -> Pending<Value> {
            Box::pin(std::future::ready(Err(Fault::Offline)))
        }
    }
}
