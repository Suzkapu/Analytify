use crate::{features::States, provider};
use analytify_auth::Problem;
use analytify_core::Source;
use analytify_platform::{self as platform, Store};
use analytify_sample::SampleSource;
use analytify_settings::Connection;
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

/// What a return from Spotify means for someone who may already be signed in here.
fn after_return(result: Result<(), Problem>, signed_in: bool) -> Result<(), Problem> {
    match result {
        // Nobody can start a sign-in while signed in, so this return is an old or a foreign one.
        Err(Problem::Cancelled) if signed_in => Ok(()),
        result => result,
    }
}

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
        use_effect(move || {
            let mut renewing = ui.renewing;
            if renewing() {
                renewing.set(false);
                session.expire();
            }
        });
        let SpotifyAnswer(answer) = use_context();
        use_future(move || {
            let answer = answer.clone();
            async move {
                session.restore(answer).await;
                // Android may have ended the app while the browser was open.
                if let Some(answer) = provider::resume_sign_in().await {
                    session.restore(Some(answer)).await;
                }
            }
        });
        session
    }

    async fn restore(mut self, answer: Option<String>) {
        if let Some(answer) = answer {
            let result = provider::finish_sign_in(&answer).await;
            match after_return(result, provider::has_session()) {
                Ok(()) => {
                    self.open(Phase::Spotify);
                    let destination = platform::read(Store::Tab, DESTINATION);
                    platform::remove(Store::Tab, DESTINATION);
                    navigator().replace(destination.unwrap_or("/stats".into()));
                }
                Err(problem) => {
                    self.phase.set(Phase::SignedOut(Some(problem)));
                    navigator().replace("/");
                }
            }
        } else if provider::has_session() {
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
        let live = provider::source().filter(|_| phase == Phase::Spotify);
        let source = live.unwrap_or_else(|| Source::new(SampleSource::default()));
        self.ui.source.set(source);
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
        match provider::sign_in(&client).await {
            Ok(Some(answer)) => self.restore(Some(answer)).await,
            // Nothing came back. The person can simply try again.
            Ok(None) => {}
            Err(problem) => self.phase.set(Phase::SignedOut(Some(problem))),
        }
    }

    /// Ends a sign-in that Spotify no longer accepts. The address stays, so signing in again leads
    /// back to the same page.
    fn expire(self) {
        provider::sign_out();
        self.open(Phase::SignedOut(Some(Problem::Expired)));
    }

    pub fn sign_out(self) {
        provider::sign_out();
        platform::remove(Store::Tab, SAMPLE);
        self.open(Phase::SignedOut(None));
        navigator().push("/");
    }

    pub fn connection(self) -> Connection {
        Connection {
            client_id: provider::saved_client_id().filter(|_| (self.phase)() == Phase::Spotify),
            sign_out: EventHandler::new(move |()| self.sign_out()),
            forget: EventHandler::new(move |()| {
                provider::forget_connection();
                self.sign_out();
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Android can hand the address of a finished sign-in to the app again when it opens it later.
    #[test]
    fn an_old_return_never_ends_a_running_session() {
        assert_eq!(after_return(Err(Problem::Cancelled), true), Ok(()));
        assert_eq!(
            after_return(Err(Problem::Cancelled), false),
            Err(Problem::Cancelled)
        );
        assert_eq!(
            after_return(Err(Problem::Denied), true),
            Err(Problem::Denied)
        );
        assert_eq!(after_return(Ok(()), false), Ok(()));
    }
}
