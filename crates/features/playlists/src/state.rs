use crate::{Added, Arrangement, Ownership};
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
    pub(crate) arrangement: Signal<Arrangement>,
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
            arrangement: Signal::new(Arrangement::default()),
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
        self.arrangement.set(Arrangement::default());
        self.enter(None);
    }

    /// The filter of the open playlist as text, see `pick_up`.
    pub fn kept_filter(self) -> String {
        self.added.peek().to_text()
    }

    /// Opens a playlist the way it was left.
    pub fn pick_up(mut self, id: &str, filter: &str) {
        self.enter(Some(id));
        self.added.set(Added::from_text(filter));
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn a_playlist_opens_the_way_it_was_left() {
        fn app(left: Rc<RefCell<Vec<Added>>>) -> Element {
            let state = PlaylistsState::provide();
            state.pick_up("night", "25");
            assert_eq!(state.kept_filter(), "25");
            // The page announces itself afterwards.
            state.enter(Some("night"));
            left.borrow_mut().push(*state.added.peek());
            state.enter(Some("morning"));
            left.borrow_mut().push(*state.added.peek());
            VNode::empty()
        }
        let left = Rc::new(RefCell::new(Vec::new()));
        VirtualDom::new_with_props(app, left.clone()).rebuild_in_place();
        assert_eq!(left.take(), [Added::Latest(25), Added::All]);
    }

    #[test]
    fn signing_out_forgets_search_filters_and_order() {
        type Left = (String, usize, Arrangement, Option<String>);
        fn app(left: Rc<RefCell<Option<Left>>>) -> Element {
            let mut state = PlaylistsState::provide();
            state.query.set("night".into());
            state.owners.set(vec![Ownership::Mine]);
            state.arrangement.set(Arrangement::ALL[2]);
            state.enter(Some("night"));
            state.reset();
            *left.borrow_mut() = Some((
                state.query.peek().clone(),
                state.owners.peek().len(),
                *state.arrangement.peek(),
                state.playlist.peek().clone(),
            ));
            VNode::empty()
        }
        let left = Rc::new(RefCell::new(None));
        VirtualDom::new_with_props(app, left.clone()).rebuild_in_place();
        let expected = (String::new(), 0, Arrangement::default(), None);
        assert_eq!(left.take(), Some(expected));
    }
}
