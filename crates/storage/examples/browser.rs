//! Runs the checks for `BrowserEngine` in a real browser. The address names the step and the title
//! of the page tells the result. `apps/client/tests/storage` opens it in Chrome.

#[cfg(target_arch = "wasm32")]
fn main() {
    use analytify_storage::{BrowserEngine, Change, Engine, StoreError, contract};

    async fn step(name: &str) -> Result<String, StoreError> {
        if name == "contract" {
            contract::check(&BrowserEngine::open("contract").await?).await?;
            return Ok("passed".into());
        }
        let engine = BrowserEngine::open("steps").await?;
        let put = |key: &str, value: String| Change::Put(key.into(), value);
        match name {
            "save" => {
                let changes = vec![put("a", "one".into()), put("b", "two".into())];
                engine.commit(changes).await?;
            }
            // The second change does not fit any more, so the first one must not stay either.
            "fill" => {
                let large = "x".repeat(20_000_000);
                let changes = vec![put("a", "changed".into()), put("c", large)];
                let failed = engine.commit(changes).await;
                assert_eq!(failed, Err(StoreError::Blocked));
            }
            // Someone else deletes the database while it is open. That must not wait for this tab.
            "deleted" => {
                engine.commit(vec![put("a", "one".into())]).await?;
                let window = web_sys::window().unwrap();
                let factory = window.indexed_db().unwrap().unwrap();
                let request = factory.delete_database("steps").unwrap();
                let gone = js_sys::Promise::new(&mut |done, _| request.set_onsuccess(Some(&done)));
                wasm_bindgen_futures::JsFuture::from(gone).await.unwrap();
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
