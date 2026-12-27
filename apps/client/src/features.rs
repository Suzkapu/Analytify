//! Every feature of the app. A new one is added here, gets its address in `pages.rs` and its place
//! in the navigation in `analytify_ui::Feature`. The compiler points out what is still missing.

use analytify_compare::CompareState;
use analytify_history::HistoryState;
use analytify_league::LeagueState;
use analytify_playlists::PlaylistsState;
use analytify_sample as sample;
use analytify_settings::AdminState;
use analytify_social::{Social, SocialState};
use analytify_stats::StatsState;
use analytify_ui::{Feature, Language};
use dioxus::prelude::*;
use std::collections::BTreeMap;

pub const STYLES: [&str; 8] = [
    analytify_auth::STYLE,
    analytify_stats::STYLE,
    analytify_history::STYLE,
    analytify_settings::STYLE,
    analytify_playlists::STYLE,
    analytify_compare::STYLE,
    analytify_social::STYLE,
    analytify_league::STYLE,
];

/// What the features remember, so that leaving a page never loses a choice.
#[derive(Clone, Copy, PartialEq)]
pub struct States {
    stats: StatsState,
    history: HistoryState,
    playlists: PlaylistsState,
    compare: CompareState,
    social: SocialState,
    league: LeagueState,
    admin: AdminState,
}

impl States {
    pub fn provide() -> Self {
        let states = Self {
            stats: StatsState::provide(),
            history: HistoryState::provide(),
            playlists: PlaylistsState::provide(),
            compare: CompareState::provide(),
            social: SocialState::provide(),
            league: LeagueState::provide(),
            admin: AdminState::provide(),
        };
        use_context_provider(|| states)
    }

    /// Forgets everything that belongs to the previous account. Naming every field means that a new
    /// feature cannot be left out by mistake.
    pub fn clear(self) {
        let Self {
            stats,
            history,
            playlists,
            compare,
            social,
            league,
            admin,
        } = self;
        stats.reset();
        history.reset();
        playlists.reset();
        compare.load(Vec::new());
        social.load(Social::default());
        league.load(Vec::new(), Vec::new());
        admin.load(Vec::new(), Vec::new());
    }

    pub fn stats(self) -> StatsState {
        self.stats
    }

    pub fn playlists(self) -> PlaylistsState {
        self.playlists
    }

    /// Fills the pages that have no server yet with invented people.
    pub fn show_sample(self, l: Language) {
        let (leagues, songs) = sample::leagues();
        self.compare.load(sample::guests());
        self.social.load(sample::social());
        self.league.load(leagues, songs);
        self.admin.load(sample::jobs(l), sample::reports(l));
    }

    /// Badges in the navigation. They only count decisions that wait for this person.
    pub fn waiting(self) -> BTreeMap<Feature, usize> {
        let social = self.social.social.read();
        let leagues = self.league.leagues.read();
        let invitations = leagues.iter().filter(|l| l.invited_until.is_some());
        BTreeMap::from([
            (Feature::Friends, social.incoming.len()),
            (Feature::Sharing, social.open_decisions()),
            (Feature::League, invitations.count()),
        ])
    }
}
