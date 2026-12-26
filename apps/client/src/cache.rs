//! Keeps the last answers of the source between two starts, so that the app shows them at once and
//! only asks for what is new. They stay until someone signs out.
//!
//! This is not the history over time, see `saving.rs` for that.

use crate::place::{self, Place};
use analytify_core::{Account, Shelf};
use analytify_platform::{self as platform, Store};
use analytify_storage::{Engine, EngineShelf, Gate, StoreError, wipe};
use std::{cell::RefCell, rc::Rc};

/// Says whether there can be answers on this device, and whether they still have to go.
const MARKER: &str = "answers";
const THERE: &str = "1";
const LEAVING: &str = "leaving";

#[derive(Default)]
pub struct Cache {
    /// Only one window of an app can have it open, so it stays open.
    engine: RefCell<Option<Rc<dyn Engine>>>,
    gate: RefCell<Option<Rc<Gate>>>,
}

impl Cache {
    async fn engine(&self) -> Result<Rc<dyn Engine>, StoreError> {
        let open = self.engine.borrow().clone();
        if let Some(engine) = open {
            return Ok(engine);
        }
        let engine = match place::open(Place::Answers).await {
            // Everything in it can be loaded again.
            Err(StoreError::Damaged(_)) => {
                place::delete(Place::Answers).await?;
                place::open(Place::Answers).await?
            }
            engine => engine?,
        };
        *self.engine.borrow_mut() = Some(engine.clone());
        Ok(engine)
    }

    /// The answers of this account. `None` if the device does not keep any, then everything is
    /// loaded as if this were the first start.
    #[cfg_attr(not(feature = "spotify"), allow(dead_code))]
    pub async fn open(&self, account: &Account) -> Option<Rc<dyn Shelf>> {
        self.finish_leaving().await;
        // Whatever can't be found again later must not be written either.
        platform::write(Store::Device, MARKER, THERE).ok()?;
        self.close();
        let gate = Rc::new(Gate::new(self.engine().await.ok()?));
        let shelf = EngineShelf::open(gate.clone(), account).await.ok()?;
        *self.gate.borrow_mut() = Some(gate);
        Some(Rc::new(shelf))
    }

    /// Whether answers stay on this device at the moment.
    pub fn is_open(&self) -> bool {
        self.gate.borrow().is_some()
    }

    /// Answers that are still on their way are not kept any more.
    fn close(&self) {
        if let Some(gate) = self.gate.take() {
            gate.set_open(false);
        }
    }

    /// Someone signs out. From now on the answers have to go, even if the app ends before `clear` is
    /// done.
    pub fn leave(&self) {
        self.close();
        if platform::read(Store::Device, MARKER).is_some() {
            let _ = platform::write(Store::Device, MARKER, LEAVING);
        }
    }

    /// Does what an earlier start could not finish.
    pub async fn finish_leaving(&self) {
        if platform::read(Store::Device, MARKER).as_deref() == Some(LEAVING) {
            let _ = self.clear().await;
        }
    }

    /// Deletes the answers of everyone.
    pub async fn clear(&self) -> Result<(), StoreError> {
        self.close();
        if platform::read(Store::Device, MARKER).is_none() {
            return Ok(());
        }
        wipe(&*self.engine().await?, None).await?;
        // Another tab can still be signed in, so the place may fill again.
        platform::write(Store::Device, MARKER, THERE).map_err(|_| StoreError::Blocked)
    }
}

// An app would use the real folder of whoever runs the tests.
#[cfg(all(test, not(feature = "native")))]
mod tests {
    use super::*;
    use analytify_core::{Answer, Question, SourceId};
    use analytify_storage::contract::now;

    fn account(id: &str) -> Account {
        Account {
            source: SourceId::Spotify,
            id: id.into(),
            former: None,
        }
    }

    fn open(cache: &Cache) -> Rc<dyn Shelf> {
        now(cache.open(&account("me"))).unwrap()
    }

    fn put(shelf: &Rc<dyn Shelf>) {
        now(shelf.put(vec![(Question::Playlists, 1.0, Answer::Playlists(vec![]))]));
    }

    fn has(shelf: &Rc<dyn Shelf>) -> bool {
        now(shelf.find(vec![Question::Playlists]))[0].is_some()
    }

    fn marker() -> Option<String> {
        platform::read(Store::Device, MARKER)
    }

    #[test]
    fn answers_stay_until_someone_signs_out() {
        let cache = Cache::default();
        assert!(!cache.is_open());
        let shelf = open(&cache);
        assert!(cache.is_open());
        put(&shelf);
        assert!(has(&open(&cache)));
        cache.leave();
        assert!(!cache.is_open());
        now(cache.clear()).unwrap();
        // A late answer does not bring anything back.
        put(&shelf);
        assert!(!has(&open(&cache)));
    }

    #[test]
    fn whoever_closes_the_app_while_signing_out_is_still_forgotten() {
        let cache = Cache::default();
        put(&open(&cache));
        cache.leave();
        assert_eq!(marker().as_deref(), Some(LEAVING));
        // The next start, before anyone signs in and also with the same account.
        now(cache.finish_leaving());
        assert_eq!(marker().as_deref(), Some(THERE));
        assert!(!has(&open(&cache)));
        put(&open(&cache));
        cache.leave();
        assert!(!has(&open(&cache)));
    }

    #[test]
    fn nothing_is_opened_for_someone_who_never_signed_in() {
        let cache = Cache::default();
        cache.leave();
        now(cache.finish_leaving());
        now(cache.clear()).unwrap();
        assert!(cache.engine.borrow().is_none());
        assert_eq!(marker(), None);
    }

    #[test]
    fn damaged_answers_are_loaded_again_without_a_question() {
        platform::write(Store::Tab, place::DAMAGED, "1").unwrap();
        let cache = Cache::default();
        let shelf = open(&cache);
        put(&shelf);
        assert!(has(&shelf));
    }
}
