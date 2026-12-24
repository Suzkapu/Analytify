use crate::{Feature, Language, Preferences};
use analytify_core::{Pending, Source, SourceError, Track};
use dioxus::prelude::*;
use std::{collections::BTreeMap, rc::Rc};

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
    attempt: Signal<u32>,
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
        self.attempt += 1;
    }
}

/// Loads data for the current selection.
///
/// `key` reads the signals that decide what to load. A change cancels the running request, so a
/// late answer never replaces a newer selection. If a retry fails, the last good result stays.
pub fn use_load<K, T>(
    mut key: impl FnMut() -> K + 'static,
    load: impl Fn(&Source, &K) -> Pending<T> + 'static,
) -> Loaded<T>
where
    K: PartialEq + 'static,
    T: 'static,
{
    let ui = use_ui();
    let mut data = use_signal(|| None::<T>);
    let mut status = use_signal(|| Status::Loading);
    let mut shown = use_signal(|| None::<(Source, K)>);
    let attempt = use_signal(|| 0);
    use_resource(move || {
        attempt();
        let source = (ui.source)();
        let key = key();
        let pending = load(&source, &key);
        async move {
            let selection = Some((source, key));
            if *shown.peek() != selection {
                data.set(None);
                shown.set(selection);
            }
            status.set(Status::Loading);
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
    }
}
