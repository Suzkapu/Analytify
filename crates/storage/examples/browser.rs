//! Runs the checks for `BrowserEngine` in a real browser. The address names the step and the title
//! of the page tells the result. `apps/client/tests/storage` opens it in Chrome.

#[cfg(target_arch = "wasm32")]
fn main() {
    use analytify_core::*;
    use analytify_storage::{BrowserEngine, Change, Engine, Library, Origin, StoreError, contract};
    use std::{
        rc::Rc,
        task::{Context, Waker},
    };
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::{JsFuture, future_to_promise};

    /// One tab deletes the last play of a song while another saves a new one.
    async fn titles() -> Result<String, StoreError> {
        let rules = StorageRules {
            plays: Retention::Unlimited,
            ..Default::default()
        };
        let account = Account {
            source: SourceId::Sample,
            id: "me".into(),
            former: None,
        };
        let mut tabs = Vec::new();
        for _ in 0..2 {
            let engine = Rc::new(BrowserEngine::open("titles").await?);
            tabs.push(Library::open(engine, account.clone(), rules).await?);
        }
        let track = Rc::new(Track {
            id: "ufer".into(),
            title: "Uferlicht".into(),
            artists: Vec::new(),
            album: Rc::new(Album {
                id: String::new(),
                title: String::new(),
                artist: String::new(),
                released: None,
                total: None,
                art: Default::default(),
                url: None,
            }),
            seconds: 200,
            explicit: false,
            url: None,
            isrc: None,
        });
        let start = Moment::new(Date::new(2026, 5, 3), 8, 0);
        let hour = |n: i64| Moment::from_utc(start.utc_ms + n * 3_600_000, 0);
        let log = |at| {
            let play = Play {
                source: SourceId::Sample,
                id: String::new(),
                track: track.clone(),
                at,
                time: Default::default(),
                heard_ms: None,
                service: None,
            };
            PlayLog::new(vec![play], Vec::new(), at)
        };
        tabs[0].keep_plays(&log(hour(0)), Origin::Device).await?;
        for round in 1..=10 {
            let last = tabs[0].plays(hour(0)).await?.plays.remove(0).id;
            let other = tabs[1].clone();
            let new = log(hour(round));
            let saving = future_to_promise(async move {
                let saved = other.keep_plays(&new, Origin::Device).await;
                assert_eq!(saved.unwrap().added, 1);
                Ok(JsValue::UNDEFINED)
            });
            tabs[0].remove_play(&last, hour(0)).await?;
            JsFuture::from(saving).await.unwrap();
            let left = tabs[0].plays(hour(0)).await?.plays;
            let titles: Vec<_> = left.iter().map(|p| p.track.title.as_str()).collect();
            assert_eq!(titles, ["Uferlicht"], "round {round}");
        }
        Ok("kept".into())
    }

    /// Someone leaves the page while a request still waits for its turn.
    async fn waiting() -> Result<String, StoreError> {
        let first = BrowserEngine::open("steps").await?;
        let second = BrowserEngine::open("steps").await?;
        let turn = first.turn().await?;
        let mut left = second.turn();
        let mut context = Context::from_waker(Waker::noop());
        assert!(left.as_mut().poll(&mut context).is_pending());
        drop(left);
        let next = second.turn();
        drop(turn);
        drop(next.await?);
        drop(first.turn().await?);
        Ok("free".into())
    }

    async fn step(name: &str) -> Result<String, StoreError> {
        if name == "contract" {
            contract::check(&BrowserEngine::open("contract").await?).await?;
            return Ok("passed".into());
        }
        if name == "titles" {
            return titles().await;
        }
        if name == "waiting" {
            return waiting().await;
        }
        let engine = BrowserEngine::open("steps").await?;
        let put = |key: &str, value: String| Change::Put(key.into(), value);
        match name {
            "save" => {
                let changes = vec![put("a", "one".into()), put("b", "two".into())];
                engine.commit(changes).await?;
            }
            // The test lets the second change fail, so the first one must not stay either.
            "refused" => {
                let changes = vec![put("a", "changed".into()), put("full", "three".into())];
                let failed = engine.commit(changes).await;
                assert_eq!(failed, Err(StoreError::Blocked));
            }
            // Someone else deletes the database while it is open. That must not wait for this tab.
            "deleted" => {
                engine.commit(vec![put("a", "one".into())]).await?;
                BrowserEngine::delete("steps").await?;
                let left = engine.keys(String::new()).await?;
                assert_eq!(left, Vec::<String>::new());
                engine.commit(vec![put("a", "new".into())]).await?;
            }
            _ => {}
        }
        let saved = engine.scan(String::new()).await?;
        let saved = saved.iter().map(|(key, value)| format!("{key}={value}"));
        Ok(saved.collect::<Vec<_>>().join(" "))
    }

    fn show(result: &str) {
        let window = web_sys::window().unwrap();
        window.document().unwrap().set_title(result);
    }

    std::panic::set_hook(Box::new(|why| show(&format!("failed {why}"))));
    wasm_bindgen_futures::spawn_local(async {
        let window = web_sys::window().unwrap();
        let name = window.location().search().unwrap();
        let result = match step(name.trim_start_matches('?')).await {
            Ok(text) => format!("done {text}"),
            Err(error) => format!("failed {error:?}"),
        };
        show(&result);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("This one needs a browser, see docs/how-to/development-setup.md.");
}
