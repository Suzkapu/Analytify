use crate::{
    cache::Cache,
    features::States,
    online::{self, Online},
    pages::Route,
    provider,
    saving::Saving,
    server::{Fault, Website},
};
use analytify_auth::Problem;
use analytify_core::{Source, SourceError};
use analytify_platform::{self as platform, FileSaved, Store};
use analytify_sample::SampleSource;
use analytify_settings::{
    self as settings, Added, Answer, Connection, Export, OnlineState, Reach, SavedData,
    SavedProblem,
};
use analytify_sync::AGREED;
use analytify_ui::{CopyReturn, Ui, open_page, replace_page, use_ui};
use dioxus::{dioxus_core::spawn_forever, prelude::*};
use std::rc::Rc;

const SAMPLE: &str = "sample";
const DESTINATION: &str = "destination";
const COPY: &str = "copy";
/// Minutes between two rounds with the server while the app is open.
const REST: u32 = 10;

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
    // Someone who is signed in was asked for one more permission.
    more: bool,
) -> Result<(), Problem> {
    match result {
        // Someone who is signed in only leaves to allow something more. Without that, the return is
        // an old or a foreign one.
        Err(Problem::Cancelled) if signed_in => Ok(()),
        Err(_) if signed_in && more => Ok(()),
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

/// What the settings say when the server got no permission.
fn fault(problem: Problem) -> Fault {
    match problem {
        Problem::Offline => Fault::Offline,
        Problem::Busy | Problem::Failed | Problem::Unreadable => Fault::TryLater,
        Problem::Storage => Fault::Storage,
        _ => Fault::Denied,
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
    AllowCollecting(String),
}

/// Who is signed in and which source the screens read from.
#[derive(Clone, Copy, PartialEq)]
pub struct Session {
    pub phase: Signal<Phase>,
    /// The way to Spotify, with the client ID, once someone asked for it.
    errand: Signal<Option<Errand>>,
    saving: CopyValue<Rc<Saving>>,
    cache: CopyValue<Rc<Cache>>,
    server: CopyValue<Rc<Online>>,
    /// The account that is open, once it is known.
    who: CopyValue<Option<String>>,
    /// What the settings show about the server.
    state: Signal<OnlineState>,
    /// Minutes until the next round with the server.
    rest: CopyValue<u32>,
    ui: Ui,
    states: States,
}

fn server() -> Online {
    let access = || -> online::Access {
        Box::pin(async {
            provider::access().await.map_err(|error| match error {
                SourceError::Offline => Fault::Offline,
                SourceError::Reconnect => Fault::Reconnect,
                _ => Fault::TryLater,
            })
        })
    };
    Online::new(Rc::new(Website), Rc::new(access))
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
            server: CopyValue::new(Rc::new(server())),
            who: CopyValue::default(),
            state: Signal::default(),
            rest: CopyValue::default(),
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
        use_effect(move || {
            let _ = (ui.returned)();
            let mut rest = session.rest;
            // The last round was just now if someone only looked away for a moment.
            if *rest.peek() + 1 < REST {
                rest.set(REST);
                spawn(session.round());
            }
        });
        // Without a device time does not pass.
        #[cfg(any(feature = "native", target_arch = "wasm32"))]
        use_future(move || async move {
            loop {
                platform::pause(std::time::Duration::from_secs(60)).await;
                session.minute().await;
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
            let for_server = provider::asks_for_server();
            let result = provider::finish_sign_in(&answer).await;
            let copy = OpenCopy::take();
            let setback = result.as_ref().err().map(|problem| setback(*problem));
            let more = copy.is_some() || for_server;
            let returned = result.as_ref().map(|_| ()).map_err(|problem| *problem);
            match after_return(returned, provider::has_session(), more) {
                Ok(()) => {
                    self.open_spotify().await;
                    if for_server {
                        spawn_forever(self.start_collecting(result.map_err(fault)));
                    }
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
    async fn open_spotify(mut self) {
        let cache = self.cache.peek().clone();
        let mut live = provider::source(&cache).await;
        let mut who = None;
        if let Some(source) = live {
            who = source.account().await.ok().map(|account| account.id);
            let agreed = who.as_deref().is_some_and(online::agreed);
            let rules = match agreed {
                true => AGREED,
                false => source.capabilities().storage,
            };
            let saving = self.saving.peek().clone();
            live = Some(saving.start(source, rules, platform::now()).await);
        }
        self.show(Phase::Spotify, live);
        self.meet(who);
        // The app loads today's lists first, so the next round already takes them along.
        self.rest.set(1);
        spawn_forever(self.round());
    }

    /// Switches the source and clears everything the previous one left behind.
    fn show(mut self, phase: Phase, live: Option<Source>) {
        if phase != Phase::Spotify {
            self.saving.peek().stop();
            self.meet(None);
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
            Errand::AllowCollecting(client) => provider::allow_collecting(client).await,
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
            Err(problem) if matches!(errand, Errand::AllowCollecting(_)) => {
                self.start_collecting(Err(fault(problem))).await;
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
        let (server, who) = (self.server.peek().clone(), self.who.peek().clone());
        // The page with the button is gone before this is done.
        spawn_forever(async move {
            cache.finish_leaving().await;
            if let Some(who) = who {
                server.leave(&who).await;
            }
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
            online: (self.state)().known,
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
                Box::pin(async move {
                    self.step_back().await;
                    saving.clear().await
                })
            }),
            wipe: Callback::new(move |()| -> Answer<()> {
                let (saving, cache) = (wipe.clone(), cache.clone());
                Box::pin(async move {
                    self.step_back().await;
                    let server = self.server.peek().clone();
                    server.forget_all().await;
                    saving.wipe().await?;
                    cache.clear().await.map_err(|_| SavedProblem::Blocked)
                })
            }),
        }
    }

    /// Shows what the switches of this account are set to.
    fn meet(mut self, who: Option<String>) {
        let phase = *self.phase.peek();
        self.state.set(OnlineState {
            reach: match (phase, &who) {
                (Phase::Spotify, Some(_)) => Reach::Checking,
                (Phase::Spotify, None) => Reach::Away(Fault::TryLater),
                _ => Reach::Sample,
            },
            ..OnlineState::default()
        });
        self.who.set(who);
        self.read_switches();
    }

    /// Another tab or a problem can have changed them as well.
    fn read_switches(mut self) {
        if let Some(who) = &*self.who.peek() {
            let mut state = self.state.write();
            (state.sync, state.known) = (online::syncs(who), online::agreed(who));
        }
    }

    /// Whether the same person is still there after something took a while.
    fn is_still(self, who: &str) -> bool {
        self.who.peek().as_deref() == Some(who)
    }

    #[cfg(any(feature = "native", target_arch = "wasm32"))]
    async fn minute(mut self) {
        let rest = *self.rest.peek();
        self.rest.set(rest.saturating_sub(1));
        if rest == 0 {
            self.rest.set(REST);
            self.round().await;
        }
    }

    /// Brings this device and the server to the same state, if someone switched that on.
    async fn round(mut self) {
        let Some(who) = self.who.peek().clone() else {
            return;
        };
        let (server, saving) = (self.server.peek().clone(), self.saving.peek().clone());
        if !online::takes_part(&who) || self.state.peek().busy {
            return;
        }
        let Ok(kept) = saving.kept() else {
            // Another tab saves already, or the device does not allow it.
            self.state.write().problem = Some(Fault::Storage);
            return;
        };
        self.state.write().busy = true;
        let done = server.round(&who, kept.library()).await;
        if !self.is_still(&who) {
            return;
        }
        self.state.write().busy = false;
        match done {
            Ok(None) => {}
            Ok(Some(done)) => {
                let mut state = self.state.write();
                state.synced = Some(platform::now());
                state.problem = None;
                drop(state);
                if done.rankings + done.plays > 0 && kept.reread().await.is_ok() {
                    self.show_arrivals(done.rankings > 0);
                }
            }
            Err(fault) => {
                self.state.write().problem = Some(fault);
                if fault == Fault::StartedOver {
                    self.ui.say(fault.text(self.ui.language()));
                }
            }
        }
        self.read_switches();
        self.look().await;
    }

    /// The open page reads its data again, without losing anything someone chose there.
    fn show_arrivals(mut self, rankings: bool) {
        let source = self.ui.source.peek().clone();
        if rankings {
            let stats = self.states.stats();
            let days = source.ranking_dates(stats.period());
            let start = self.ui.prefs.peek().compare_start;
            stats.days_arrived(start, &days);
        }
        self.ui.source.set(source);
    }

    /// Whether there is a server, and what it does for this account.
    async fn look(mut self) {
        let Some(who) = self.who.peek().clone() else {
            return;
        };
        let server = self.server.peek().clone();
        let seen = server.look(&who).await;
        if !self.is_still(&who) {
            return;
        }
        let mut state = self.state.write();
        match seen {
            Ok(collecting) => {
                state.collecting = collecting;
                state.reach = Reach::Ready;
            }
            Err(fault) => state.reach = Reach::Away(fault),
        }
    }

    /// Runs something that a switch asked for, and says how it went.
    async fn switch<T>(mut self, work: impl Future<Output = Result<T, Fault>>) -> bool {
        self.state.write().busy = true;
        let result = work.await;
        self.state.write().busy = false;
        if let Err(fault) = result {
            self.ui.say(fault.text(self.ui.language()));
        }
        self.read_switches();
        result.is_ok()
    }

    /// From now on music stays on this device, so the source has to know.
    async fn agree(self) {
        if self.saving.peek().kept().is_ok() {
            self.round().await;
        } else {
            self.open_spotify().await;
        }
    }

    async fn set_sync(self, on: bool) {
        let (Some(who), l) = (self.who.peek().clone(), self.ui.language()) else {
            return;
        };
        let server = self.server.peek().clone();
        if !on {
            server.stop_sync(&who, self.state.peek().collecting.is_some());
            self.read_switches();
            self.ui.say(l.t(
                "Sync ist auf diesem Gerät aus. Gespeicherte Musik bleibt.",
                "Sync is off on this device. Saved music stays.",
            ));
        } else if self.switch(server.start_sync(&who)).await {
            self.agree().await;
            self.ui.say(l.t("Sync ist an.", "Sync is on."));
        }
    }

    async fn set_collecting(mut self, on: bool) {
        let Some(who) = self.who.peek().clone() else {
            return;
        };
        if on {
            let Some(client) = provider::saved_client_id() else {
                return;
            };
            let _ = platform::write(Store::Tab, DESTINATION, "/settings/sync");
            self.errand.set(Some(Errand::AllowCollecting(client)));
            return;
        }
        let server = self.server.peek().clone();
        if self.switch(server.stop_collecting(&who)).await {
            self.state.write().collecting = None;
            let l = self.ui.language();
            self.ui.say(l.t(
                "Die Erfassung ist aus. Was da ist, bleibt.",
                "Collection is off. What is there stays.",
            ));
        }
    }

    /// Goes on after Spotify asked for the permission of the server.
    async fn start_collecting(self, permit: Result<Option<String>, Fault>) {
        let (Some(who), l) = (self.who.peek().clone(), self.ui.language()) else {
            return;
        };
        let permit = match permit {
            Ok(Some(permit)) => permit,
            Ok(None) | Err(Fault::Denied) => {
                return self.ui.say(l.t(
                    "Ohne die Erlaubnis bleibt die Erfassung, wie sie war.",
                    "Without the permission, collection stays as it was.",
                ));
            }
            Err(fault) => return self.ui.say(fault.text(l)),
        };
        let server = self.server.peek().clone();
        if self.switch(server.start_collecting(&who, &permit)).await {
            self.agree().await;
            self.look().await;
            self.ui
                .say(l.t("Die Erfassung ist an.", "Collection is on."));
        }
    }

    async fn delete_online(mut self) {
        let Some(who) = self.who.peek().clone() else {
            return;
        };
        let server = self.server.peek().clone();
        if self.switch(server.delete(&who)).await {
            self.state.write().collecting = None;
            let l = self.ui.language();
            self.ui
                .say(l.t("Online ist nichts mehr da.", "Nothing is left online."));
        }
    }

    /// Ends the exchange, so that nothing comes back while saved music is deleted.
    async fn step_back(self) {
        if let Some(who) = &*self.who.peek() {
            online::step_back(who);
        }
        let server = self.server.peek().clone();
        server.settle().await;
        self.read_switches();
    }

    /// The page with a switch can be left before the server answers, so its work goes on without it.
    pub fn online(self) -> settings::Online {
        settings::Online {
            state: (self.state)(),
            look: EventHandler::new(move |()| {
                spawn_forever(self.look());
            }),
            sync: EventHandler::new(move |on| {
                spawn_forever(self.set_sync(on));
            }),
            collect: EventHandler::new(move |on| {
                spawn_forever(self.set_collecting(on));
            }),
            sync_now: EventHandler::new(move |()| {
                spawn_forever(self.round());
            }),
            delete: EventHandler::new(move |()| {
                spawn_forever(self.delete_online());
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
    fn the_settings_explain_why_the_server_got_no_permission() {
        assert_eq!(fault(Problem::Offline), Fault::Offline);
        assert_eq!(fault(Problem::Storage), Fault::Storage);
        for later in [Problem::Busy, Problem::Failed, Problem::Unreadable] {
            assert_eq!(fault(later), Fault::TryLater);
        }
        for no in [Problem::Cancelled, Problem::Denied] {
            assert_eq!(fault(no), Fault::Denied);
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
