use crate::{Added, Ownership, Sort};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tab {
    #[default]
    Songs,
    Artists,
    Albums,
    Analysis,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Order {
    /// As in the playlist for songs, most songs first for artists and albums.
    #[default]
    Usual,
    Name,
    NewestAdded,
}

/// Search, order and open entry of one tab. Every tab keeps its own.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct View {
    pub query: String,
    pub order: Order,
    pub open: Option<String>,
}

pub const STEP: usize = 80;

#[derive(Clone, Copy, PartialEq)]
pub struct PlaylistsState {
    pub(crate) query: Signal<String>,
    pub(crate) owners: Signal<Vec<Ownership>>,
    pub(crate) sort: Signal<Sort>,
    pub(crate) descending: Signal<bool>,
    pub(crate) playlist: Signal<Option<String>>,
    pub(crate) tab: Signal<Tab>,
    pub(crate) views: Signal<[View; 3]>,
    pub(crate) features: Signal<bool>,
    pub(crate) added: Signal<Added>,
    pub(crate) shown: Signal<usize>,
}

impl PlaylistsState {
    pub fn provide() -> Self {
        use_context_provider(|| Self {
            query: Signal::new(String::new()),
            owners: Signal::new(Vec::new()),
            sort: Signal::new(Sort::default()),
            descending: Signal::new(false),
            playlist: Signal::new(None),
            tab: Signal::new(Tab::default()),
            views: Signal::new(Default::default()),
            features: Signal::new(true),
            added: Signal::new(Added::default()),
            shown: Signal::new(STEP),
        })
    }

    pub fn reset(mut self) {
        self.show_everything();
        self.sort.set(Sort::default());
        self.descending.set(false);
        self.enter(None);
    }

    pub(crate) fn show_everything(mut self) {
        self.query.set(String::new());
        self.owners.set(Vec::new());
    }

    /// Starts fresh for another playlist. Coming back to the same one keeps everything.
    pub(crate) fn enter(mut self, id: Option<&str>) {
        if self.playlist.peek().as_deref() == id {
            return;
        }
        self.playlist.set(id.map(str::to_owned));
        self.tab.set(Tab::default());
        self.views.set(Default::default());
        self.features.set(true);
        self.added.set(Added::All);
        self.shown.set(STEP);
    }

    pub(crate) fn view(&self) -> View {
        let index = (self.tab)() as usize;
        self.views.read().get(index).cloned().unwrap_or_default()
    }

    pub(crate) fn change(mut self, change: impl FnOnce(&mut View)) {
        let index = *self.tab.peek() as usize;
        if let Some(view) = self.views.write().get_mut(index) {
            change(view);
        }
    }

    pub(crate) fn toggle(self, id: &str) {
        self.change(|view| {
            view.open = (view.open.as_deref() != Some(id)).then(|| id.to_owned());
        });
    }
}
