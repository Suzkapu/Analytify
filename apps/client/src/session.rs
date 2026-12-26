use crate::{cache::Cache, features::States, pages::Route, provider, saving::Saving};
use analytify_auth::Problem;
use analytify_core::{Source, SourceError};
use analytify_platform::{self as platform, FileSaved, Store};
use analytify_sample::SampleSource;
use analytify_settings::{Added, Answer, Connection, Export, SavedData, SavedProblem};
use analytify_ui::{CopyReturn, Ui, open_page, replace_page, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

const SAMPLE: &str = "sample";
const DESTINATION: &str = "destination";
const COPY: &str = "copy";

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
fn after_return(
    result: Result<(), Problem>,
    signed_in: bool,
    copying: bool,
) -> Result<(), Problem> {
    match result {
        // Someone who is signed in only leaves to allow saving a copy. Without that, the return is
        // an old or a foreign one.
        Err(Problem::Cancelled) if signed_in => Ok(()),
        Err(_) if signed_in && copying => Ok(()),
        result => result,
    }
}

/// What the open copy says when nobody could allow saving. A lost connection is not a no.
fn setback(problem: Problem) -> SourceError {
    match problem {
        Problem::Offline => SourceError::Offline,
        Problem::Busy => SourceError::Busy,
        Problem::Unreadable => SourceError::Unreadable,
        Problem::Failed => SourceError::Failed,
        _ => SourceError::Permission,
    }
}

/// The copy someone was saving when Spotify had to ask. It holds no songs, those are loaded again.
#[derive(Clone, PartialEq, Debug)]
struct OpenCopy {
    playlist: String,
    filter: String,
    name: String,
}

impl OpenCopy {
    fn to_text(&self) -> String {
        format!("{}\n{}\n{}", self.playlist, self.filter, self.name)
    }

    fn from_text(text: &str) -> Option<Self> {
        let mut parts = text.splitn(3, '\n').map(str::to_string);
        Some(Self {
            playlist: parts.next()?,
            filter: parts.next()?,
            name: parts.next()?,
        })
    }

    fn take() -> Option<Self> {
        let text = platform::read(Store::Tab, COPY)?;
        platform::remove(Store::Tab, COPY);
        Self::from_text(&text)
    }
}

/// Why someone is sent to Spotify.
#[derive(Clone, PartialEq)]
enum Errand {
    SignIn(String),
    AllowSaving(String),
}

/// Who is signed in and which source the screens read from.
#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub phase: Signal<Phase>,
    /// The way to Spotify, with the client ID, once someone asked for it.
    errand: Signal<Option<Errand>>,
    saving: CopyValue<Rc<Saving>>,
    cache: CopyValue<Rc<Cache>>,
    ui: Ui,
    states: States,
}

impl Session {
    pub fn provide() -> Self {
        let ui = use_ui();
        let states = use_context::<States>();
        let session = use_context_provider(|| Self {
            phase: Signal::new(Phase::Checking),
            errand: Signal::new(None),
            saving: CopyValue::default(),
            cache: CopyValue::default(),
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
            if let Some(errand) = (session.errand)() {
                spawn(session.visit_spotify(errand));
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
            let copy = OpenCopy::take();
            let setback = result.err().map(setback);
            match after_return(result, provider::has_session(), copy.is_some()) {
                Ok(()) => {
                    self.open_spotify().await;
                    if let Some(copy) = copy {
                        self.go_on(copy, setback);
                    }
                    let destination = platform::read(Store::Tab, DESTINATION);
                    platform::remove(Store::Tab, DESTINATION);
                    replace_page(destination.unwrap_or("/stats".into()));
                }
                Err(problem) => {
                    self.phase.set(Phase::SignedOut(Some(problem)));
                    replace_page("/");
                }
            }
        } else if provider::has_session() {
            self.open_spotify().await;
        } else if platform::read(Store::Tab, SAMPLE).is_some() {
            self.show(Phase::Sample, None);
        } else {
            self.phase.set(Phase::SignedOut(None));
            let cache = self.cache.peek().clone();
            cache.finish_leaving().await;
        }
    }

    /// Brings back the playlist and the open copy, whatever the person answered.
    fn go_on(mut self, copy: OpenCopy, setback: Option<SourceError>) {
        self.states
            .playlists()
            .pick_up(&copy.playlist, &copy.filter);
        self.ui.copy_return.set(Some(CopyReturn {
            from: copy.playlist,
            name: copy.name,
            setback,
        }));
    }

    /// Finds out whose data it is before anything is shown, if it may be saved.
    async fn open_spotify(self) {
        let cache = self.cache.peek().clone();
        let mut live = provider::source(&cache).await;
        if let Some(source) = live {
            let saving = self.saving.peek().clone();
            live = Some(saving.start(source, platform::now()).await);
        }
        self.show(Phase::Spotify, live);
    }

    /// Switches the source and clears everything the previous one left behind.
    fn show(mut self, phase: Phase, live: Option<Source>) {
        if phase != Phase::Spotify {
            self.saving.peek().stop();
        }
        self.states.clear();
        if phase == Phase::Sample {
            self.states.show_sample(self.ui.language());
        }
        self.ui.toast.set(None);
        self.ui.copy.set(None);
        self.ui.copy_return.set(None);
        let source = live.unwrap_or_else(|| Source::new(SampleSource::default()));
        self.ui.source.set(source);
        self.phase.set(phase);
    }

    pub fn open_sample(self) {
        let _ = platform::write(Store::Tab, SAMPLE, "1");
        platform::remove(Store::Tab, DESTINATION);
        self.show(Phase::Sample, None);
    }

    /// Keeps the page a signed-out visitor asked for, so that signing in leads back to it.
    pub fn remember(self, path: &str) {
        if matches!((self.phase)(), Phase::SignedOut(_)) {
            let _ = platform::write(Store::Tab, DESTINATION, path);
        }
    }

    /// Leaves for Spotify.
    pub fn connect(mut self, client_id: &str) {
        platform::remove(Store::Tab, COPY);
        self.errand.set(Some(Errand::SignIn(client_id.into())));
    }

    /// Leaves for Spotify to allow new playlists, and comes back to the same copy.
    pub fn allow_saving(mut self, playlist: &str, name: &str) {
        let Some(client) = provider::saved_client_id() else {
            return;
        };
        let copy = OpenCopy {
            playlist: playlist.into(),
            filter: self.states.playlists().kept_filter(),
            name: name.into(),
        };
        let _ = platform::write(Store::Tab, COPY, &copy.to_text());
        let path = Route::Playlist {
            id: playlist.into(),
        };
        let _ = platform::write(Store::Tab, DESTINATION, &path.to_string());
        self.errand.set(Some(Errand::AllowSaving(client)));
    }

    async fn visit_spotify(mut self, errand: Errand) {
        let answer = match &errand {
            Errand::SignIn(client) => provider::sign_in(client).await,
            Errand::AllowSaving(client) => provider::allow_saving(client).await,
        };
        match answer {
            Ok(Some(answer)) => self.restore(Some(answer)).await,
            // Nothing came back. The person can simply try again.
            Ok(None) => {}
            // Whoever is signed in stays signed in.
            Err(problem) if matches!(errand, Errand::AllowSaving(_)) => {
                if let Some(copy) = OpenCopy::take() {
                    self.ui.copy.set(None);
                    self.go_on(copy, Some(setback(problem)));
                }
            }
            Err(problem) => self.phase.set(Phase::SignedOut(Some(problem))),
        }
    }

    /// Ends the sign-in and deletes what Spotify answered.
    fn leave_spotify(self) {
        provider::sign_out();
        platform::remove(Store::Tab, COPY);
        let cache = self.cache.peek().clone();
        cache.leave();
        // The page with the button is gone before this is done.
        dioxus::dioxus_core::spawn_forever(async move {
            cache.finish_leaving().await;
        });
    }

    /// Ends a sign-in that Spotify no longer accepts. The address stays, so signing in again leads
    /// back to the same page.
    fn expire(self) {
        self.leave_spotify();
        self.show(Phase::SignedOut(Some(Problem::Expired)), None);
    }

    pub fn sign_out(self) {
        self.leave_spotify();
        platform::remove(Store::Tab, SAMPLE);
        self.show(Phase::SignedOut(None), None);
        open_page("/");
    }

    pub fn saved_data(self) -> SavedData {
        let saving = self.saving.peek().clone();
        // Every button gets its own handle, because its work goes on after the click.
        let [export, import, clear, wipe] = std::array::from_fn(|_| saving.clone());
        let cache = self.cache.peek().clone();
        SavedData {
            state: saving.state(),
            remembered: cache.is_open(),
            export: Callback::new(move |what: Export| -> Answer<FileSaved> {
                let saving = export.clone();
                let language = self.ui.language();
                Box::pin(async move { saving.export(what, language).await })
            }),
            import: Callback::new(move |text: String| -> Answer<Added> {
                let saving = import.clone();
                Box::pin(async move { saving.import(&text).await })
            }),
            clear: Callback::new(move |()| -> Answer<()> {
                let saving = clear.clone();
                Box::pin(async move { saving.clear().await })
            }),
            wipe: Callback::new(move |()| -> Answer<()> {
                let (saving, cache) = (wipe.clone(), cache.clone());
                Box::pin(async move {
                    saving.wipe().await?;
                    cache.clear().await.map_err(|_| SavedProblem::Blocked)
                })
            }),
        }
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
        let cancelled = || Err(Problem::Cancelled);
        assert_eq!(after_return(cancelled(), true, false), Ok(()));
        assert_eq!(after_return(cancelled(), false, false), cancelled());
        let denied = || Err(Problem::Denied);
        assert_eq!(after_return(denied(), true, false), denied());
        assert_eq!(after_return(Ok(()), false, false), Ok(()));
    }

    #[test]
    fn a_failed_question_about_saving_never_signs_anyone_out() {
        for problem in [Problem::Cancelled, Problem::Denied, Problem::Offline] {
            assert_eq!(after_return(Err(problem), true, true), Ok(()));
            assert_eq!(after_return(Err(problem), false, true), Err(problem));
        }
    }

    #[test]
    fn a_lost_connection_is_not_a_no() {
        assert_eq!(setback(Problem::Offline), SourceError::Offline);
        assert_eq!(setback(Problem::Busy), SourceError::Busy);
        assert_eq!(setback(Problem::Unreadable), SourceError::Unreadable);
        assert_eq!(setback(Problem::Failed), SourceError::Failed);
        for no in [Problem::Cancelled, Problem::Denied] {
            assert_eq!(setback(no), SourceError::Permission);
        }
    }

    #[test]
    fn an_open_copy_survives_the_way_to_spotify() {
        let copy = OpenCopy {
            playlist: "night".into(),
            filter: "2026-05-01 2026-05-14".into(),
            name: "Mix\n2".into(),
        };
        assert_eq!(OpenCopy::from_text(&copy.to_text()), Some(copy));
        assert_eq!(OpenCopy::from_text("night"), None);
        platform::write(Store::Tab, COPY, "night\n\nMix").unwrap();
        assert_eq!(OpenCopy::take().unwrap().name, "Mix");
        assert_eq!(OpenCopy::take(), None);
    }
}
