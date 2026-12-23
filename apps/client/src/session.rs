use crate::features::States;
use analytify_auth::Problem;
use analytify_core::{Source, SourceError};
use analytify_platform::{self as platform, Store};
use analytify_sample::SampleSource;
use analytify_settings::Connection;
use analytify_spotify::{self as spotify, AuthError, SpotifySource};
use analytify_ui::{Ui, use_ui};
use dioxus::prelude::*;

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
    states: States,
}

impl Session {
    pub fn provide() -> Self {
        let ui = use_ui();
        let states = use_context::<States>();
        let session = use_context_provider(|| Self {
            phase: Signal::new(Phase::Checking),
            connecting: Signal::new(None),
            ui,
            states,
        });
        use_effect(move || {
            let mut waiting = ui.waiting;
            waiting.set(states.waiting());
        });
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
        self.states.clear();
        if phase == Phase::Sample {
            self.states.show_sample(self.ui.language());
        }
        self.ui.toast.set(None);
        self.ui.source.set(match phase {
            Phase::Spotify => Source::new(SpotifySource),
            _ => Source::new(SampleSource::default()),
        });
        self.phase.set(phase);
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
