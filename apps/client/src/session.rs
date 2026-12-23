use analytify_auth::Problem;
use analytify_compare::CompareState;
use analytify_core::{Source, SourceError};
use analytify_history::HistoryState;
use analytify_league::LeagueState;
use analytify_platform::{self as platform, Store};
use analytify_playlists::PlaylistsState;
use analytify_sample::{self as sample, SampleSource};
use analytify_settings::{AdminState, Connection};
use analytify_social::{Social, SocialState};
use analytify_spotify::{self as spotify, AuthError, SpotifySource};
use analytify_stats::StatsState;
use analytify_ui::{Feature, Ui, use_ui};
use dioxus::prelude::*;
use std::collections::BTreeMap;

const SAMPLE: &str = "sample";
const DESTINATION: &str = "destination";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Nothing personal is shown until the check is done.
    Checking,
    SignedOut(Option<Problem>),
    Sample,
    Spotify,
}

/// What Spotify sent back with this page load.
#[derive(Clone)]
pub struct SpotifyAnswer(pub Option<String>);

/// Who is signed in and which source the screens read from.
#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub phase: Signal<Phase>,
    /// The client ID to sign in with, once someone asked for it.
    connecting: Signal<Option<String>>,
    ui: Ui,
    stats: StatsState,
    history: HistoryState,
    playlists: PlaylistsState,
    compare: CompareState,
    social: SocialState,
    league: LeagueState,
    admin: AdminState,
}

impl Session {
    pub fn provide() -> Self {
        let ui = use_ui();
        let (stats, history, playlists) = (use_context(), use_context(), use_context());
        let (compare, social, league) = (use_context(), use_context(), use_context());
        let admin = use_context();
        let session = use_context_provider(|| Self {
            phase: Signal::new(Phase::Checking),
            connecting: Signal::new(None),
            ui,
            stats,
            history,
            playlists,
            compare,
            social,
            league,
            admin,
        });
        use_effect(move || session.count_waiting());
        // Runs here and not in the button, because the page with the button may be gone by the time
        // the browser comes back.
        use_effect(move || {
            if let Some(client) = (session.connecting)() {
                spawn(session.visit_spotify(client));
            }
        });
        let SpotifyAnswer(answer) = use_context();
        use_future(move || session.restore(answer.clone()));
        session
    }

    async fn restore(mut self, answer: Option<String>) {
        if let Some(answer) = answer {
            match spotify::finish_sign_in(&answer).await {
                Ok(()) => {
                    self.open(Phase::Spotify);
                    let destination = platform::read(Store::Tab, DESTINATION);
                    platform::remove(Store::Tab, DESTINATION);
                    navigator().replace(destination.unwrap_or("/stats".into()));
                }
                Err(error) => {
                    self.phase.set(Phase::SignedOut(Some(problem(error))));
                    navigator().replace("/");
                }
            }
        } else if spotify::has_session() {
            self.open(Phase::Spotify);
        } else if platform::read(Store::Tab, SAMPLE).is_some() {
            self.open(Phase::Sample);
        } else {
            self.phase.set(Phase::SignedOut(None));
        }
    }

    /// Switches the source and clears everything the previous one left behind.
    fn open(mut self, phase: Phase) {
        self.stats.reset();
        self.history.reset();
        self.playlists.reset();
        if phase == Phase::Sample {
            let l = self.ui.language();
            let (leagues, songs) = sample::leagues();
            self.compare.load(sample::guests());
            self.social.load(sample::social());
            self.league.load(leagues, songs);
            self.admin.load(sample::jobs(l), sample::reports(l));
        } else {
            self.compare.load(Vec::new());
            self.social.load(Social::default());
            self.league.load(Vec::new(), Vec::new());
            self.admin.load(Vec::new(), Vec::new());
        }
        self.ui.toast.set(None);
        self.ui.source.set(match phase {
            Phase::Spotify => Source::new(SpotifySource),
            _ => Source::new(SampleSource::default()),
        });
        self.phase.set(phase);
    }

    /// Badges in the navigation. They only count decisions that wait for this person.
    fn count_waiting(mut self) {
        let social = self.social.social.read();
        let leagues = self.league.leagues.read();
        let invitations = leagues.iter().filter(|l| l.invited_until.is_some());
        let counts = [
            (Feature::Friends, social.incoming.len()),
            (Feature::Sharing, social.open_decisions()),
            (Feature::League, invitations.count()),
        ];
        self.ui.waiting.set(BTreeMap::from(counts));
    }

    pub fn open_sample(self) {
        let _ = platform::write(Store::Tab, SAMPLE, "1");
        platform::remove(Store::Tab, DESTINATION);
        self.open(Phase::Sample);
    }

    /// Keeps the page a signed-out visitor asked for, so that signing in leads back to it.
    pub fn remember(self, path: &str) {
        if matches!((self.phase)(), Phase::SignedOut(_)) {
            let _ = platform::write(Store::Tab, DESTINATION, path);
        }
    }

    /// Leaves for Spotify.
    pub fn connect(mut self, client_id: &str) {
        self.connecting.set(Some(client_id.into()));
    }

    async fn visit_spotify(mut self, client: String) {
        match spotify::sign_in(&client).await {
            Ok(Some(answer)) => self.restore(Some(answer)).await,
            // Nothing came back. The person can simply try again.
            Ok(None) => {}
            Err(error) => self.phase.set(Phase::SignedOut(Some(problem(error)))),
        }
    }

    pub fn sign_out(self) {
        spotify::sign_out();
        platform::remove(Store::Tab, SAMPLE);
        self.open(Phase::SignedOut(None));
        navigator().push("/");
    }

    pub fn connection(self) -> Connection {
        Connection {
            client_id: spotify::saved_client_id().filter(|_| (self.phase)() == Phase::Spotify),
            sign_out: EventHandler::new(move |()| self.sign_out()),
            forget: EventHandler::new(move |()| {
                spotify::forget_connection();
                self.sign_out();
            }),
        }
    }
}

fn problem(error: AuthError) -> Problem {
    match error {
        AuthError::InvalidId => Problem::InvalidId,
        AuthError::Storage => Problem::Storage,
        AuthError::Cancelled => Problem::Cancelled,
        AuthError::Source(SourceError::Reconnect) => Problem::Expired,
        AuthError::Source(SourceError::Busy) => Problem::Busy,
        AuthError::Source(SourceError::Denied | SourceError::Unsupported) => Problem::Denied,
        AuthError::Source(SourceError::Offline) => Problem::Offline,
    }
}
