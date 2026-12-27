//! Questions to the server for sync and collecting. It stands behind the address of the website.

use std::{future::Future, pin::Pin};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Question {
    pub way: Way,
    /// What follows `/api/v1`.
    pub path: String,
    /// What this device got when it signed in there.
    pub key: Option<String>,
    pub body: String,
}

pub type Pending<T> = Pin<Box<dyn Future<Output = Result<T, Fault>>>>;

pub trait Server {
    fn ask(&self, question: Question) -> Pending<String>;
}

/// Why there is no answer. The settings explain each of them.
pub use analytify_settings::OnlineProblem as Fault;

/// What an answer means. A website without the server answers with its own page.
fn understood(status: u16, body: String) -> Result<String, Fault> {
    let json = serde_json::from_str::<serde_json::Value>(&body);
    let Ok(json) = json else {
        return Err(match status {
            200..=299 | 404 | 405 => Fault::Missing,
            _ => Fault::TryLater,
        });
    };
    if (200..=299).contains(&status) {
        return Ok(body);
    }
    Err(match json["error"].as_str().unwrap_or_default() {
        "signed-out" => Fault::SignedOut,
        "started-over" => Fault::StartedOver,
        "reconnect" => Fault::Reconnect,
        "denied" => Fault::Denied,
        "other-account" => Fault::OtherAccount,
        "full" => Fault::Full,
        _ => Fault::TryLater,
    })
}

/// The server of the website. Apps know the address of the website.
pub struct Website;

fn address(path: &str) -> String {
    format!("{}/api/v1{path}", analytify_platform::origin())
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;

    impl Server for Website {
        fn ask(&self, question: Question) -> Pending<String> {
            use gloo_net::http::Method;
            use gloo_net::http::RequestBuilder;
            Box::pin(async move {
                let method = match question.way {
                    Way::Get => Method::GET,
                    Way::Post => Method::POST,
                    Way::Put => Method::PUT,
                    Way::Delete => Method::DELETE,
                };
                let mut request = RequestBuilder::new(&address(&question.path)).method(method);
                if let Some(key) = question.key {
                    request = request.header("Authorization", &format!("Bearer {key}"));
                }
                let request = match question.way {
                    Way::Get => request.build(),
                    _ => {
                        let request = request.header("Content-Type", "application/json");
                        request.body(question.body)
                    }
                };
                let request = request.map_err(|_| Fault::TryLater)?;
                let answer = request.send().await.map_err(|_| Fault::Offline)?;
                let text = answer.text().await.map_err(|_| Fault::Offline)?;
                understood(answer.status(), text)
            })
        }
    }
}

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native {
    use super::*;

    impl Server for Website {
        fn ask(&self, question: Question) -> Pending<String> {
            use reqwest::{Client, Method};
            use std::{sync::OnceLock, time::Duration};
            static CLIENT: OnceLock<Client> = OnceLock::new();
            Box::pin(async move {
                let client = CLIENT.get_or_init(|| {
                    let client = Client::builder().https_only(true);
                    // A part of the music can be a few megabytes.
                    let client = client.timeout(Duration::from_secs(60)).build();
                    client.expect("the certificates are part of the app")
                });
                let method = match question.way {
                    Way::Get => Method::GET,
                    Way::Post => Method::POST,
                    Way::Put => Method::PUT,
                    Way::Delete => Method::DELETE,
                };
                let mut request = client.request(method, address(&question.path));
                if let Some(key) = question.key {
                    request = request.bearer_auth(key);
                }
                if question.way != Way::Get {
                    request = request.header("Content-Type", "application/json");
                    request = request.body(question.body);
                }
                let answer = request.send().await.map_err(|_| Fault::Offline)?;
                let status = answer.status().as_u16();
                let text = answer.text().await.map_err(|_| Fault::Offline)?;
                understood(status, text)
            })
        }
    }
}

/// Without a device a test says what the server answers.
#[cfg(not(any(feature = "native", target_arch = "wasm32")))]
impl Server for Website {
    fn ask(&self, question: Question) -> Pending<String> {
        use analytify_platform::pretend::{Request, ask};
        Box::pin(async move {
            let way = match question.way {
                Way::Get => "GET",
                Way::Post => "POST",
                Way::Put => "PUT",
                Way::Delete => "DELETE",
            };
            let request = Request {
                way,
                url: address(&question.path),
                key: question.key,
                body: question.body,
            };
            let (status, text) = ask(request).await.ok_or(Fault::Offline)?;
            understood(status, text)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_says_why() {
        let error = |status, name: &str| understood(status, format!(r#"{{"error":"{name}"}}"#));
        assert_eq!(error(401, "signed-out"), Err(Fault::SignedOut));
        assert_eq!(error(409, "started-over"), Err(Fault::StartedOver));
        assert_eq!(error(403, "reconnect"), Err(Fault::Reconnect));
        assert_eq!(error(403, "denied"), Err(Fault::Denied));
        assert_eq!(error(403, "other-account"), Err(Fault::OtherAccount));
        assert_eq!(error(507, "full"), Err(Fault::Full));
        assert_eq!(error(503, "try-later"), Err(Fault::TryLater));
        assert_eq!(error(503, "from the future"), Err(Fault::TryLater));
        assert_eq!(understood(200, "{}".into()), Ok("{}".into()));
    }

    /// Unknown addresses of the website show the app itself.
    #[test]
    fn a_website_without_the_server_is_recognised() {
        let page = || "<!doctype html>".to_string();
        assert_eq!(understood(200, page()), Err(Fault::Missing));
        assert_eq!(understood(404, page()), Err(Fault::Missing));
        assert_eq!(understood(405, page()), Err(Fault::Missing));
        // The website is there, and the server behind it is just starting again.
        assert_eq!(understood(502, page()), Err(Fault::TryLater));
        assert_eq!(understood(429, page()), Err(Fault::TryLater));
    }
}
