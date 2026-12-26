//! Lets one request at a time renew the sign-in. Spotify's key for that works only once, so a page
//! that loads two lists at the same moment would otherwise sign the person out.

use std::{
    future::poll_fn,
    sync::{Mutex, MutexGuard},
    task::{Poll, Waker},
};

pub struct Queue(Mutex<Waiting>);

struct Waiting {
    taken: bool,
    others: Vec<Waker>,
}

/// Ends when it is dropped, also if the page behind it was left in the meantime.
pub struct Turn<'a>(&'a Queue);

impl Queue {
    pub const fn new() -> Self {
        Self(Mutex::new(Waiting {
            taken: false,
            others: Vec::new(),
        }))
    }

    fn waiting(&self) -> MutexGuard<'_, Waiting> {
        self.0.lock().unwrap_or_else(|broken| broken.into_inner())
    }

    pub async fn turn(&self) -> Turn<'_> {
        poll_fn(|context| {
            let mut waiting = self.waiting();
            if waiting.taken {
                waiting.others.push(context.waker().clone());
                return Poll::Pending;
            }
            waiting.taken = true;
            Poll::Ready(Turn(self))
        })
        .await
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let others = {
            let mut waiting = self.0.waiting();
            waiting.taken = false;
            std::mem::take(&mut waiting.others)
        };
        // Whoever comes first gets the next turn, the rest waits again.
        others.into_iter().for_each(Waker::wake);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        pin::pin,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        task::{Context, Wake},
    };

    #[derive(Default)]
    struct Bell(AtomicUsize);
    impl Wake for Bell {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn the_next_one_starts_when_the_first_is_done_or_gone() {
        let queue = Queue::new();
        let bell = Arc::new(Bell::default());
        let waker = bell.clone().into();
        let mut context = Context::from_waker(&waker);
        let (mut first, mut second) = (pin!(queue.turn()), pin!(queue.turn()));
        let Poll::Ready(turn) = first.as_mut().poll(&mut context) else {
            panic!("nobody is before the first")
        };
        assert!(second.as_mut().poll(&mut context).is_pending());
        assert_eq!(bell.0.load(Ordering::Relaxed), 0);
        drop(turn);
        assert_eq!(bell.0.load(Ordering::Relaxed), 1);
        assert!(second.as_mut().poll(&mut context).is_ready());
        // Its turn was dropped at once, so the way is free again.
        assert!(pin!(queue.turn()).poll(&mut context).is_ready());
    }
}
