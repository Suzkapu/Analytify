//! What every engine has to do. Each engine runs these checks in its own tests.

use crate::{Change, Engine, StoreError};
use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

/// Finishes work that never waits for anything outside, such as memory or a file.
pub fn now<T>(work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = work.as_mut().poll(&mut context) {
            return value;
        }
        std::hint::spin_loop();
    }
}

fn put(key: &str, value: &str) -> Change {
    Change::Put(key.into(), value.into())
}

fn owned(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| k.to_string()).collect()
}

/// Expects an empty engine and panics at the first difference.
pub async fn check(engine: &dyn Engine) -> Result<(), StoreError> {
    assert_eq!(engine.keys(String::new()).await?, owned(&[]));
    assert_eq!(engine.read(owned(&["a/1"])).await?, [None]);

    let text = "Über „Ufer“\n\"quoted\" 🎵";
    engine
        .commit(vec![
            put("a/2", "two"),
            put("b/1", text),
            put("a/10", "ten"),
        ])
        .await?;
    engine.commit(vec![put("a/1", "one")]).await?;

    // Keys are ordered like text. Neither neighbours nor longer names slip into a prefix.
    engine
        .commit(vec![put("a", "x"), put("ab/1", "y"), put("a0", "z")])
        .await?;
    assert_eq!(
        engine.keys("a/".into()).await?,
        owned(&["a/1", "a/10", "a/2"])
    );
    let pairs = engine.scan("a/".into()).await?;
    let values: Vec<_> = pairs.iter().map(|(_, value)| value.as_str()).collect();
    assert_eq!(values, ["one", "ten", "two"]);

    // Answers follow the question, with a gap for whatever is missing.
    let found = engine.read(owned(&["b/1", "none", "a/1", "b/1"])).await?;
    let one = Some("one".to_string());
    let text = Some(text.to_string());
    assert_eq!(found, [text.clone(), None, one, text]);

    // The last change to a key counts, also within one commit.
    engine
        .commit(vec![
            put("a/1", "old"),
            Change::Remove("a/1".into()),
            Change::Remove("a/2".into()),
            put("a/2", "new"),
            Change::Remove("never/there".into()),
        ])
        .await?;
    let found = engine.read(owned(&["a/1", "a/2"])).await?;
    assert_eq!(found, [None, Some("new".to_string())]);

    engine.commit(Vec::new()).await?;
    assert_eq!(engine.keys(String::new()).await?.len(), 6);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MemoryEngine, Task};

    /// Confirms everything and keeps nothing.
    struct Forgetful(MemoryEngine);
    impl Engine for Forgetful {
        fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
            self.0.read(keys)
        }
        fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
            self.0.keys(prefix)
        }
        fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
            self.0.scan(prefix)
        }
        fn commit(&self, _: Vec<Change>) -> Task<'_, ()> {
            Box::pin(async { Ok(()) })
        }
    }

    #[test]
    #[should_panic(expected = "left")]
    fn the_checks_notice_an_engine_that_loses_data() {
        let _ = now(check(&Forgetful(MemoryEngine::default())));
    }
}
