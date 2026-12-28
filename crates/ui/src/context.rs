use crate::{Feature, Language, Preferences};
use analytify_core::{Pending, Source, SourceError, Track};
use dioxus::prelude::*;
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
    task::{Context, Poll, Waker},
};

/// A short message at the bottom, optionally with a way back.
#[derive(Clone, PartialEq)]
pub struct Toast {
    pub text: String,
    pub undo: Option<Callback<()>>,
}

/// Songs someone wants to save as a new playlist.
#[derive(Clone, PartialEq)]
pub struct CopyDraft {
    pub name: String,
    /// The playlist they come from, if there is only one.
    pub from: Option<String>,
    pub songs: Vec<Rc<Track>>,
    /// Why the provider's question just came to nothing. `Permission` means the person said no.
    pub setback: Option<SourceError>,
}

/// A copy to go on with once its playlist is loaded again.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CopyReturn {
    pub from: String,
    pub name: String,
    pub setback: Option<SourceError>,
}

/// State that every screen shares.
#[derive(Clone, Copy, PartialEq)]
pub struct Ui {
    pub prefs: Signal<Preferences>,
    pub device_language: Signal<Language>,
    pub system_dark: Signal<bool>,
    pub source: Signal<Source>,
    /// Decisions waiting for the user, by feature.
    pub waiting: Signal<BTreeMap<Feature, usize>>,
    pub toast: Signal<Option<Toast>>,
    pub copy: Signal<Option<CopyDraft>>,
    pub copy_return: Signal<Option<CopyReturn>>,
    /// Someone asked to sign in again, because the source no longer accepts the running sign-in.
    pub renewing: Signal<bool>,
    /// Goes up whenever someone comes back to the app, maybe hours later.
    pub returned: Signal<u32>,
}

impl Ui {
    pub fn language(&self) -> Language {
        self.prefs
            .read()
            .language
            .unwrap_or((self.device_language)())
    }

    pub fn say(mut self, text: impl Into<String>) {
        self.toast.set(Some(Toast {
            text: text.into(),
            undo: None,
        }));
    }

    pub fn say_with_undo(mut self, text: impl Into<String>, undo: Callback<()>) {
        self.toast.set(Some(Toast {
            text: text.into(),
            undo: Some(undo),
        }));
    }

    pub fn waiting_in(&self, feature: Feature) -> usize {
        self.waiting.read().get(&feature).copied().unwrap_or(0)
    }
}

/// Call once in the root component.
pub fn provide_ui(
    prefs: impl FnOnce() -> Preferences,
    language: impl FnOnce() -> Language,
    dark: impl FnOnce() -> bool,
    source: impl FnOnce() -> Source,
) -> Ui {
    use_context_provider(|| Ui {
        prefs: Signal::new(prefs()),
        device_language: Signal::new(language()),
        system_dark: Signal::new(dark()),
        source: Signal::new(source()),
        waiting: Signal::new(BTreeMap::new()),
        toast: Signal::new(None),
        copy: Signal::new(None),
        copy_return: Signal::new(None),
        renewing: Signal::new(false),
        returned: Signal::new(0),
    })
}

pub fn use_ui() -> Ui {
    use_context()
}

pub fn use_lang() -> Language {
    use_ui().language()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Loading,
    Ready,
    Failed(SourceError),
}

/// Data from the source together with the state of the latest request.
pub struct Loaded<T: 'static> {
    pub data: Signal<Option<T>>,
    pub status: Signal<Status>,
    /// Asks again whenever it is set.
    attempt: Signal<()>,
    source: Signal<Source>,
}

impl<T> Clone for Loaded<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Loaded<T> {}
impl<T> PartialEq for Loaded<T> {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}

impl<T> Loaded<T> {
    pub fn retry(mut self) {
        self.source.peek().refresh();
        self.attempt.set(());
    }
}

/// The first request of a screen and its answer, if that is there already.
struct First<K, T> {
    source: Source,
    key: K,
    pending: Option<Pending<T>>,
    /// The way to an older answer, if it is not there at once.
    older: Option<Pending<T>>,
    answer: Option<T>,
}

/// An older answer to show until the new one is there.
fn remembered<K, T>(
    source: &Source,
    key: &K,
    load: impl Fn(&Source, &K) -> Pending<T>,
) -> Option<Pending<T>> {
    Some(load(&source.remembered()?, key))
}

/// Looks once whether something is there already. Whoever really waits for it leaves another waker
/// later.
fn look<T>(pending: &mut Pending<T>) -> Poll<Result<T, SourceError>> {
    pending
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
}

impl<K, T> First<K, T> {
    fn ask(source: Source, key: K, load: impl Fn(&Source, &K) -> Pending<T>) -> Self
    where
        T: 'static,
    {
        let mut pending = load(&source, &key);
        let (pending, mut answer) = match look(&mut pending) {
            Poll::Ready(Ok(answer)) => (None, Some(answer)),
            Poll::Ready(Err(error)) => (Some(analytify_core::ready(Err(error))), None),
            Poll::Pending => (Some(pending), None),
        };
        let mut older = None;
        if answer.is_none()
            && let Some(mut pending) = remembered(&source, &key, &load)
        {
            match look(&mut pending) {
                Poll::Ready(known) => answer = known.ok(),
                Poll::Pending => older = Some(pending),
            }
        }
        Self {
            source,
            key,
            pending,
            older,
            answer,
        }
    }
}

/// Loads data for the current selection. What is known already shows with the first picture of the
/// page, so that going back does not flicker and finds the place where someone was.
///
/// `key` reads the signals that decide what to load. A change cancels the running request, so a
/// late answer never replaces a newer selection. If a retry fails, the last good result stays. So
/// does an older answer that the source remembers. It shows until the new one is there.
/// Someone who comes back to the app after a while gets the latest data.
pub fn use_load<K, T>(
    mut key: impl FnMut() -> K + 'static,
    load: impl Fn(&Source, &K) -> Pending<T> + 'static,
) -> Loaded<T>
where
    K: PartialEq + Clone + 'static,
    T: 'static,
{
    let ui = use_ui();
    let first = use_hook(|| {
        let first = First::ask(ui.source.peek().clone(), key(), &load);
        Rc::new(RefCell::new(Some(first)))
    });
    let known = || first.borrow_mut().as_mut()?.answer.take();
    let mut data = use_signal(known);
    let mut status = use_signal(|| match &*first.borrow() {
        Some(First { pending: None, .. }) => Status::Ready,
        _ => Status::Loading,
    });
    let mut shown = use_signal(|| {
        let first = first.borrow();
        first.as_ref().map(|f| (f.source.clone(), f.key.clone()))
    });
    let attempt = use_signal(|| ());
    let seen = use_hook(|| Rc::new(Cell::new(*ui.returned.peek())));
    use_resource(move || {
        attempt();
        // The source knows whether its last answer is still recent.
        let returned = (ui.returned)();
        let came_back = seen.replace(returned) != returned;
        // Only the person may try again after that. By itself it would make things worse.
        let refused = matches!(
            *status.peek(),
            Status::Failed(SourceError::Busy | SourceError::UsedUp)
        );
        let source = (ui.source)();
        let key = key();
        // This runs once while the screen opens, so nothing can have changed since the first request.
        let (pending, older) = match first.borrow_mut().take() {
            Some(first) => (first.pending, first.older),
            None if came_back && refused => (None, None),
            None => (Some(load(&source, &key)), remembered(&source, &key, &load)),
        };
        async move {
            // The answer was there from the start, or nobody should ask now.
            let Some(pending) = pending else { return };
            let selection = Some((source, key));
            if *shown.peek() != selection {
                data.set(None);
                shown.set(selection);
            }
            status.set(Status::Loading);
            if data.peek().is_none()
                && let Some(older) = older
                && let Ok(known) = older.await
            {
                data.set(Some(known));
            }
            match pending.await {
                Ok(value) => {
                    data.set(Some(value));
                    status.set(Status::Ready);
                }
                Err(error) => status.set(Status::Failed(error)),
            }
        }
    });
    Loaded {
        data,
        status,
        attempt,
        source: ui.source,
    }
}
