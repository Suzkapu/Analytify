//! Which sign-in an address belongs to that the browser opened the app with.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const PAUSE: Duration = Duration::from_millis(300);

/// Splits an address of this app into path and query. Pages on the way may add a slash or a fragment.
pub fn parts(address: &str, scheme: &str) -> (String, String) {
    let address = address.strip_prefix(scheme).unwrap_or("/");
    let (address, _) = address.split_once('#').unwrap_or((address, ""));
    let (path, query) = address.split_once('?').unwrap_or((address, ""));
    let path = match path.trim_end_matches('/') {
        "" => "/",
        path => path,
    };
    (path.into(), query.into())
}

/// Waits until `next` hands out the return to `path` that contains `proof`.
///
/// `next` hands out every address once. Someone who leaves the browser and starts again would
/// otherwise have two waiting sign-ins, and the abandoned one could take the answer and drop it.
/// So only the latest one keeps waiting. `newest` counts them.
pub async fn wait(
    newest: &AtomicU64,
    mut next: impl FnMut() -> (String, String),
    path: &str,
    proof: &str,
) -> Option<String> {
    let own = newest.fetch_add(1, Ordering::Relaxed) + 1;
    loop {
        tokio::time::sleep(PAUSE).await;
        if newest.load(Ordering::Relaxed) != own {
            return None;
        }
        let (asked, query) = next();
        eprintln!("tick {own} {asked}");
        if asked == path && query.split('&').any(|part| part == proof) {
            return Some(query);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const SCHEME: &str = "net.dynv6.analytify:/";

    fn split(address: &str) -> (String, String) {
        parts(address, SCHEME)
    }

    #[test]
    fn a_return_address_has_a_path_and_a_query() {
        let expected = ("/callback".to_string(), "code=1&state=abc".to_string());
        assert_eq!(
            split("net.dynv6.analytify://callback?code=1&state=abc"),
            expected
        );
        assert_eq!(
            split("net.dynv6.analytify://callback/?code=1&state=abc#_=_"),
            expected
        );
        assert_eq!(split(""), ("/".into(), String::new()));
        assert_eq!(split("https://example.org/callback?code=1").0, "/");
    }

    /// Every address is handed out once, so an abandoned attempt must not take the answer.
    #[tokio::test]
    async fn an_abandoned_sign_in_never_takes_the_answer_of_the_next_one() {
        let newest = AtomicU64::new(0);
        let inbox = RefCell::new(None::<String>);
        let next = || split(&inbox.take().unwrap_or_default());
        let first = wait(&newest, next, "/callback", "state=first");
        let second = wait(&newest, next, "/callback", "state=second");
        let browser = async {
            tokio::time::sleep(PAUSE / 2).await;
            inbox.replace(Some(
                "net.dynv6.analytify://callback?code=1&state=second".into(),
            ));
        };
        let all = async { tokio::join!(first, second, browser) };
        let (first, second, ()) = tokio::time::timeout(PAUSE * 10, all)
            .await
            .expect("the answer was lost");
        assert_eq!(first, None);
        assert_eq!(second.as_deref(), Some("code=1&state=second"));
    }

    #[tokio::test]
    async fn an_answer_from_elsewhere_is_ignored() {
        let newest = AtomicU64::new(0);
        let answers = RefCell::new(vec![
            "net.dynv6.analytify://callback?code=1&state=abc",
            "net.dynv6.analytify://elsewhere?code=2&state=abc",
            "net.dynv6.analytify://callback?code=3&state=abcd",
        ]);
        let next = || split(answers.borrow_mut().pop().unwrap_or_default());
        let answer = wait(&newest, next, "/callback", "state=abc").await;
        assert_eq!(answer.as_deref(), Some("code=1&state=abc"));
    }
}
