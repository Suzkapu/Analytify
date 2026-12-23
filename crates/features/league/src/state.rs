use crate::League;
use analytify_core::Track;
use dioxus::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq)]
pub struct LeagueState {
    pub leagues: Signal<Vec<League>>,
    pub(crate) current: Signal<Option<String>>,
    /// Songs that can be found when choosing a pick.
    pub(crate) songs: Signal<Vec<Rc<Track>>>,
}

impl LeagueState {
    pub fn provide() -> Self {
        use_context_provider(|| Self {
            leagues: Signal::new(Vec::new()),
            current: Signal::new(None),
            songs: Signal::new(Vec::new()),
        })
    }

    pub fn load(mut self, leagues: Vec<League>, songs: Vec<Rc<Track>>) {
        self.leagues.set(leagues);
        self.songs.set(songs);
        self.current.set(None);
    }

    /// Leagues I belong to, in the order in which I joined them.
    pub(crate) fn joined(&self) -> Vec<League> {
        let leagues = self.leagues.read();
        leagues
            .iter()
            .filter(|l| l.me().is_some())
            .cloned()
            .collect()
    }

    /// The league chosen here, then the favourite, then the first one I joined.
    pub(crate) fn shown(&self, favourite: Option<&str>) -> Option<League> {
        let joined = self.joined();
        let current = self.current.read();
        let find = |id: &str| joined.iter().find(|l| l.id == id).cloned();
        current
            .as_deref()
            .and_then(find)
            .or_else(|| favourite.and_then(find))
            .or_else(|| joined.first().cloned())
    }

    pub(crate) fn change(mut self, id: &str, change: impl FnOnce(&mut League)) {
        if let Some(league) = self.leagues.write().iter_mut().find(|l| l.id == id) {
            change(league);
        }
    }
}
