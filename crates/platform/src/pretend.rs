//! What a test says in place of everyone outside the app. Without a word from a test there is no
//! connection.

use crate::Handover;
use std::{
    cell::{Cell, RefCell},
    future::poll_fn,
    task::{Poll, Waker},
    time::Duration,
};

/// A question to an address on the internet.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Request {
    /// `GET` and so on.
    pub way: &'static str,
    pub url: String,
    /// What it proves with that it may ask, if anything.
    pub key: Option<String>,
    pub body: String,
}

/// The status and the text. `None` if there is no connection.
pub type Reply = Option<(u16, String)>;

type Answering = Box<dyn FnMut(&Request) -> Reply>;

thread_local! {
    static ANSWERING: RefCell<Option<Answering>> = const { RefCell::new(None) };
    static HELD: RefCell<Option<String>> = const { RefCell::new(None) };
    static WAITING: RefCell<Vec<Waker>> = const { RefCell::new(Vec::new()) };
    static MINUTES: Cell<u64> = const { Cell::new(0) };
    static LISTENING: RefCell<Option<Box<dyn FnMut()>>> = const { RefCell::new(None) };
    /// Breaks since the last minute.
    static BREAKS: Cell<u32> = const { Cell::new(0) };
    static FULL: Cell<bool> = const { Cell::new(false) };
    static OFFLINE: Cell<bool> = const { Cell::new(false) };
    static SHARING: Cell<Handover> = const { Cell::new(Handover::Failed) };
    static SHARED: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    static TITLE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Answers every question of this test.
pub fn answer_with(answering: impl FnMut(&Request) -> Reply + 'static) {
    ANSWERING.set(Some(Box::new(answering)));
}

/// Answers from addresses with this part stay on their way until `let_go`.
pub fn hold(part: &str) {
    HELD.set(Some(part.into()));
}

pub fn let_go() {
    HELD.set(None);
    WAITING.take().into_iter().for_each(Waker::wake);
}

/// Time only passes when a test says so. Breaks of less than a minute are over at once, or once a
/// held answer may arrive.
pub fn a_minute_passes() {
    MINUTES.set(MINUTES.get() + 1);
    BREAKS.set(0);
    WAITING.take().into_iter().for_each(Waker::wake);
}

pub(crate) async fn pause(time: Duration) {
    BREAKS.set(BREAKS.get() + 1);
    assert!(BREAKS.get() < 1000, "the app waits for something forever");
    let end = MINUTES.get() + time.as_secs() / 60;
    poll_fn(|context| {
        if MINUTES.get() < end || HELD.with_borrow(Option::is_some) {
            WAITING.with_borrow_mut(|waiting| waiting.push(context.waker().clone()));
            return Poll::Pending;
        }
        Poll::Ready(())
    })
    .await;
}

/// Someone comes back to the app after looking at something else. Only the app that started last
/// is still there to hear it.
pub fn come_back() {
    LISTENING.with_borrow_mut(|listening| listening.iter_mut().for_each(|tell| tell()));
}

pub(crate) fn listen(tell: impl FnMut() + 'static) {
    LISTENING.set(Some(Box::new(tell)));
}

/// Asks what a test put in place of the internet.
pub async fn ask(request: Request) -> Reply {
    let reply = ANSWERING.with_borrow_mut(|answering| answering.as_mut()?(&request));
    poll_fn(|context| {
        let held = HELD.with_borrow(|part| part.as_ref().is_some_and(|p| request.url.contains(p)));
        if held {
            WAITING.with_borrow_mut(|waiting| waiting.push(context.waker().clone()));
            return Poll::Pending;
        }
        Poll::Ready(())
    })
    .await;
    reply
}

/// From now on the device refuses to save anything, or allows it again.
pub fn refuse_saving(refuses: bool) {
    FULL.set(refuses);
}

pub(crate) fn is_full() -> bool {
    FULL.get()
}

/// From now on the device knows that it has no connection, or that it has one again.
pub fn lose_connection(lost: bool) {
    OFFLINE.set(lost);
}

pub(crate) fn is_connected() -> bool {
    !OFFLINE.get()
}

/// What happens to every link that someone passes on from now on. Until then nothing works.
pub fn sharing_ends_with(end: Handover) {
    SHARING.set(end);
}

pub(crate) fn share(title: &str, link: &str) -> Handover {
    SHARED.with_borrow_mut(|shared| shared.push((title.into(), link.into())));
    SHARING.get()
}

/// Title and address of every link that someone wanted to pass on since the last look.
pub fn shared() -> Vec<(String, String)> {
    SHARED.take()
}

pub(crate) fn name_tab(title: &str) {
    TITLE.set(title.into());
}

/// The name of the browser tab.
pub fn title() -> String {
    TITLE.with_borrow(String::clone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{StorageBlocked, Store, WayBack, path_and_query, read, write};
    use std::{pin::pin, task::Context};

    fn look<T>(work: &mut std::pin::Pin<&mut impl Future<Output = T>>) -> Poll<T> {
        work.as_mut().poll(&mut Context::from_waker(Waker::noop()))
    }

    fn question(url: &str) -> Request {
        Request {
            way: "GET",
            url: url.into(),
            key: None,
            body: String::new(),
        }
    }

    #[test]
    fn nobody_answers_until_a_test_says_something() {
        assert_eq!(look(&mut pin!(ask(question("a")))), Poll::Ready(None));
        answer_with(|request| (request.url == "a").then(|| (200, "yes".into())));
        let yes = Some((200, "yes".to_string()));
        assert_eq!(look(&mut pin!(ask(question("a")))), Poll::Ready(yes));
        assert_eq!(look(&mut pin!(ask(question("b")))), Poll::Ready(None));
    }

    #[test]
    fn a_held_answer_arrives_once_it_may() {
        answer_with(|_| Some((200, String::new())));
        hold("slow");
        let mut slow = pin!(ask(question("slow/one")));
        assert_eq!(look(&mut slow), Poll::Pending);
        assert!(look(&mut pin!(ask(question("quick")))).is_ready());
        assert_eq!(look(&mut slow), Poll::Pending);
        let mut short = pin!(crate::pause(Duration::from_secs(1)));
        assert_eq!(look(&mut short), Poll::Pending);
        let_go();
        assert!(look(&mut short).is_ready());
        assert!(look(&mut slow).is_ready());
    }

    #[test]
    fn a_long_break_ends_when_the_test_says_so() {
        assert!(look(&mut pin!(crate::pause(Duration::from_secs(59)))).is_ready());
        let mut long = pin!(crate::pause(Duration::from_secs(120)));
        assert_eq!(look(&mut long), Poll::Pending);
        a_minute_passes();
        assert_eq!(look(&mut long), Poll::Pending);
        a_minute_passes();
        assert!(look(&mut long).is_ready());
    }

    #[test]
    #[should_panic(expected = "forever")]
    fn waiting_without_an_end_fails_the_test() {
        while look(&mut pin!(crate::pause(Duration::from_millis(50)))).is_ready() {}
    }

    #[test]
    fn whoever_listens_hears_every_return() {
        let heard = std::rc::Rc::new(Cell::new(0));
        let count = heard.clone();
        come_back();
        crate::on_return(move || count.set(count.get() + 1));
        come_back();
        come_back();
        assert_eq!(heard.get(), 2);
    }

    #[test]
    fn a_full_device_keeps_what_it_has() {
        write(Store::Device, "key", "old").unwrap();
        refuse_saving(true);
        assert_eq!(write(Store::Device, "key", "new"), Err(StorageBlocked));
        assert_eq!(read(Store::Device, "key").unwrap(), "old");
        refuse_saving(false);
        assert_eq!(write(Store::Device, "key", "new"), Ok(()));
    }

    #[test]
    fn the_device_tells_what_became_of_a_link() {
        let mut first = pin!(crate::share_link("Mine", "https://a.example"));
        assert_eq!(look(&mut first), Poll::Ready(Handover::Failed));
        sharing_ends_with(Handover::Copied);
        let mut second = pin!(crate::share_link("Yours", "https://b.example"));
        assert_eq!(look(&mut second), Poll::Ready(Handover::Copied));
        let link = |title: &str, link: &str| (title.to_string(), link.to_string());
        let both = [
            link("Mine", "https://a.example"),
            link("Yours", "https://b.example"),
        ];
        assert_eq!(shared(), both);
        assert!(shared().is_empty());
    }

    #[test]
    fn the_connection_can_be_lost_and_the_tab_has_a_name() {
        assert!(crate::is_online());
        lose_connection(true);
        assert!(!crate::is_online());
        lose_connection(false);
        assert!(crate::is_online());
        assert_eq!(title(), "");
        crate::set_title("One");
        crate::set_title("Two");
        assert_eq!(title(), "Two");
    }

    #[test]
    fn the_app_can_start_on_the_way_back() {
        assert_eq!(path_and_query(), ("/".into(), String::new()));
        write(Store::Tab, "browser.opened", "/callback?code=1").unwrap();
        assert_eq!(path_and_query(), ("/callback".into(), "?code=1".into()));
        let way = WayBack;
        assert_eq!(look(&mut pin!(way.visit("there", "x"))), Poll::Ready(None));
        assert_eq!(read(Store::Tab, "browser.visited").unwrap(), "there");
    }
}
