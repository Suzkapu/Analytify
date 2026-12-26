//! Keeps the last answers of the source between two starts, so that the app shows them at once and
//! only asks for what is new. They stay until someone signs out.
//!
//! This is not the history over time, see `saving.rs` for that.

use crate::place::{self, Place};
use analytify_core::{Account, Answer, Finding, Putting, Question, Shelf};
use analytify_platform::{self as platform, Store};
use analytify_storage::{Engine, EngineShelf, Gate, StoreError, wipe};
use std::{
    cell::{Cell, RefCell},
    future::poll_fn,
    pin::{Pin, pin},
    rc::Rc,
    task::Poll,
    time::Duration,
};

/// Says whether there can be answers on this device, and whether they still have to go.
const MARKER: &str = "answers";
const THERE: &str = "1";
const LEAVING: &str = "leaving";

/// The device is much faster than this. If not, loading everything anew is the better choice.
const LIMIT: Duration = Duration::from_secs(2);

/// Waits for the device, but not forever. Browsers have been known to never answer.
async fn within_limit<T>(work: impl Future<Output = T>) -> Option<T> {
    let (mut work, mut limit) = (pin!(work), pin!(platform::pause(LIMIT)));
    poll_fn(|context| {
        if let Poll::Ready(value) = work.as_mut().poll(context) {
            return Poll::Ready(Some(value));
        }
        limit.as_mut().poll(context).map(|()| None)
    })
    .await
}

/// A shelf that nobody waits for longer than once. After that it counts as empty.
struct Patience {
    shelf: Rc<dyn Shelf>,
    over: Rc<Cell<bool>>,
}

impl Patience {
    fn new(shelf: Rc<dyn Shelf>) -> Self {
        let over = Rc::default();
        Self { shelf, over }
    }

    fn ask<T: 'static>(
        &self,
        work: impl FnOnce(&dyn Shelf) -> Pin<Box<dyn Future<Output = T>>>,
        otherwise: T,
    ) -> Pin<Box<dyn Future<Output = T>>> {
        if self.over.get() {
            return Box::pin(std::future::ready(otherwise));
        }
        let (work, over) = (work(&*self.shelf), self.over.clone());
        Box::pin(async move {
            within_limit(work).await.unwrap_or_else(|| {
                over.set(true);
                otherwise
            })
        })
    }
}

impl Shelf for Patience {
    fn find(&self, questions: Vec<Question>) -> Finding {
        let nothing = vec![None; questions.len()];
        self.ask(|shelf| shelf.find(questions), nothing)
    }
    fn put(&self, answers: Vec<(Question, f64, Answer)>) -> Putting {
        self.ask(|shelf| shelf.put(answers), ())
    }
    fn forget(&self, question: Question) -> Putting {
        self.ask(|shelf| shelf.forget(question), ())
    }
}

#[derive(Default)]
pub struct Cache {
    /// Only one window of an app can have it open, so it stays open.
    engine: RefCell<Option<Rc<dyn Engine>>>,
    gate: RefCell<Option<Rc<Gate>>>,
}

#[cfg_attr(not(feature = "spotify"), allow(dead_code))]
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
    pub async fn open(&self, account: &Account) -> Option<Rc<dyn Shelf>> {
        within_limit(self.shelf(account)).await?
    }

    async fn shelf(&self, account: &Account) -> Option<Rc<dyn Shelf>> {
        // What someone else left has to go first. The marker stays until that worked.
        if !self.finish_leaving().await {
            return None;
        }
        // Whatever can't be found again later must not be written either.
        platform::write(Store::Device, MARKER, THERE).ok()?;
        self.close();
        let gate = Rc::new(Gate::new(self.engine().await.ok()?));
        let shelf = EngineShelf::open(gate.clone(), account).await.ok()?;
        *self.gate.borrow_mut() = Some(gate);
        Some(Rc::new(Patience::new(Rc::new(shelf))))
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

    /// Does what an earlier start could not finish. Says whether nothing is left to do.
    pub async fn finish_leaving(&self) -> bool {
        let leaving = platform::read(Store::Device, MARKER).as_deref() == Some(LEAVING);
        !leaving || self.clear().await.is_ok()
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
    use analytify_core::SourceId;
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

    /// The result of something that must not wait forever.
    fn soon<T>(work: impl Future<Output = T>) -> T {
        let mut work = std::pin::pin!(work);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..10 {
            if let std::task::Poll::Ready(value) = work.as_mut().poll(&mut context) {
                return value;
            }
        }
        panic!("still waits")
    }

    #[test]
    fn a_deletion_that_failed_is_not_forgotten() {
        let cache = Cache::default();
        put(&open(&cache));
        cache.leave();
        // The next start, while another window has the place.
        let next = Cache::default();
        platform::write(Store::Tab, place::CLOSED, "1").unwrap();
        assert!(soon(next.open(&account("other"))).is_none());
        assert_eq!(marker().as_deref(), Some(LEAVING));
        platform::remove(Store::Tab, place::CLOSED);
        assert!(soon(next.open(&account("other"))).is_some());
        assert_eq!(marker().as_deref(), Some(THERE));
    }

    #[test]
    fn a_device_that_never_answers_does_not_stop_the_start() {
        platform::write(Store::Tab, place::SILENT, "1").unwrap();
        assert!(soon(Cache::default().open(&account("me"))).is_none());
    }

    /// Takes every question and never answers.
    #[derive(Default)]
    struct Silent(std::cell::Cell<usize>);

    impl Shelf for Silent {
        fn find(&self, _: Vec<Question>) -> Finding {
            self.0.set(self.0.get() + 1);
            Box::pin(std::future::pending())
        }
        fn put(&self, _: Vec<(Question, f64, Answer)>) -> Putting {
            self.0.set(self.0.get() + 1);
            Box::pin(std::future::pending())
        }
        fn forget(&self, _: Question) -> Putting {
            self.0.set(self.0.get() + 1);
            Box::pin(std::future::pending())
        }
    }

    #[test]
    fn whoever_never_answers_is_asked_only_once() {
        for first in 0..3 {
            let silent = Rc::<Silent>::default();
            let shelf = Patience::new(silent.clone());
            for step in [first, 0, 1, 2] {
                match step {
                    0 => assert_eq!(soon(shelf.find(vec![Question::Plays])), [None]),
                    1 => soon(shelf.put(vec![])),
                    _ => soon(shelf.forget(Question::Plays)),
                }
            }
            assert_eq!(silent.0.get(), 1);
        }
    }
}
