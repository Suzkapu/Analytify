//! A long list that is on its way. It rests while nobody looks at it, and goes on from there for
//! whoever comes next.

use crate::{Arrived, Pending, PlaylistSong, SourceError};
use std::{
    cell::{Cell, RefCell},
    future::poll_fn,
    rc::Rc,
    sync::{Arc, Mutex, MutexGuard},
    task::{Context, Poll, Wake, Waker},
};

type Songs = Vec<PlaylistSong>;

/// What is there so far, and how often something arrived.
#[derive(Default)]
struct Beginning {
    songs: RefCell<Songs>,
    parts: Cell<usize>,
}

/// Everyone who waits for the same list.
#[derive(Default)]
struct Audience(Mutex<Vec<Waker>>);

impl Audience {
    fn wakers(&self) -> MutexGuard<'_, Vec<Waker>> {
        self.0.lock().unwrap_or_else(|broken| broken.into_inner())
    }

    fn join(&self, waker: &Waker) {
        let mut wakers = self.wakers();
        if !wakers.iter().any(|known| known.will_wake(waker)) {
            wakers.push(waker.clone());
        }
    }
}

impl Wake for Audience {
    fn wake(self: Arc<Self>) {
        let wakers = std::mem::take(&mut *self.wakers());
        wakers.into_iter().for_each(Waker::wake);
    }
}

pub struct Arriving {
    beginning: Rc<Beginning>,
    work: RefCell<Pending<Songs>>,
    end: RefCell<Option<Result<Songs, SourceError>>>,
    audience: Arc<Audience>,
}

impl Arriving {
    pub fn new(load: impl FnOnce(Arrived) -> Pending<Songs>) -> Self {
        let beginning = Rc::new(Beginning::default());
        let heard = beginning.clone();
        let work = load(Rc::new(move |songs| {
            *heard.songs.borrow_mut() = songs.to_vec();
            heard.parts.set(heard.parts.get() + 1);
        }));
        Self {
            beginning,
            work: RefCell::new(work),
            end: RefCell::default(),
            audience: Arc::default(),
        }
    }

    /// Goes on as long as someone polls the answer. `arrived` first hears what is there already.
    pub fn follow(self: Rc<Self>, arrived: Arrived) -> Pending<Songs> {
        let mut heard = 0;
        Box::pin(poll_fn(move |context| {
            self.audience.join(context.waker());
            self.go_on();
            if heard != self.beginning.parts.get() {
                heard = self.beginning.parts.get();
                arrived(&self.beginning.songs.borrow());
            }
            match &*self.end.borrow() {
                Some(end) => Poll::Ready(end.clone()),
                None => Poll::Pending,
            }
        }))
    }

    fn go_on(&self) {
        if self.end.borrow().is_some() {
            return;
        }
        let waker = Waker::from(self.audience.clone());
        let mut work = self.work.borrow_mut();
        if let Poll::Ready(end) = work.as_mut().poll(&mut Context::from_waker(&waker)) {
            *self.end.borrow_mut() = Some(end);
        }
    }
}
