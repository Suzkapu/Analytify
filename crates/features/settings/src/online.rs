use crate::screen::Section;
use analytify_core::Moment;
use analytify_ui::{Confirm, Language, Switch, use_ui};
use dioxus::prelude::*;

/// Why something with the server did not work.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OnlineProblem {
    Offline,
    /// There is no server at this address.
    Missing,
    /// The server does not know this device. The app signs in again on its own.
    SignedOut,
    /// Everything was deleted there, from this or another device.
    StartedOver,
    /// Spotify does not accept the permission any more.
    Reconnect,
    Denied,
    /// The permission came from someone else.
    OtherAccount,
    TryLater,
    /// The server has no room for more.
    Full,
    /// This device has no room, or its data is damaged.
    Storage,
}

impl OnlineProblem {
    pub fn text(self, l: Language) -> &'static str {
        match self {
            Self::Offline => l.t(
                "Der Server ist gerade nicht erreichbar.",
                "The server cannot be reached right now.",
            ),
            Self::Missing => l.t(
                "Diese Website hat noch keinen Server dafür.",
                "This website does not have a server for it yet.",
            ),
            Self::SignedOut => l.t(
                "Der Server kennt dieses Gerät nicht mehr. Versuche es noch einmal.",
                "The server does not know this device any more. Try again.",
            ),
            Self::StartedOver => l.t(
                "Die Online-Daten wurden gelöscht. Sync ist auf diesem Gerät deshalb aus.",
                "The online data was deleted, so sync is off on this device.",
            ),
            Self::Reconnect => l.t(
                "Spotify braucht deine Erlaubnis noch einmal.",
                "Spotify needs your permission once more.",
            ),
            Self::Denied => l.t("Spotify lehnt das ab.", "Spotify refuses this."),
            Self::OtherAccount => l.t(
                "Das war ein anderes Spotify-Konto. Es wurde nichts geändert.",
                "That was another Spotify account. Nothing was changed.",
            ),
            Self::TryLater => l.t(
                "Das hat gerade nicht geklappt. Versuche es später noch einmal.",
                "That did not work right now. Try again later.",
            ),
            Self::Full => l.t(
                "Auf dem Server ist kein Platz mehr für neue Musik von deinen Geräten.",
                "The server has no more room for new music from your devices.",
            ),
            Self::Storage => l.t(
                "Dieses Gerät kann die Daten nicht speichern. Vielleicht ist kein Platz mehr frei.",
                "This device cannot save the data. There may be no space left.",
            ),
        }
    }
}

/// Whether the switches can do anything.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Reach {
    /// Invented data stays here.
    #[default]
    Sample,
    Checking,
    Ready,
    Away(OnlineProblem),
}

/// What the server does for this account while the app is closed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Collecting {
    pub last: Option<Moment>,
    pub problem: Option<OnlineProblem>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct OnlineState {
    pub reach: Reach,
    /// This device sends and receives.
    pub sync: bool,
    /// Something is on its way.
    pub busy: bool,
    pub synced: Option<Moment>,
    pub problem: Option<OnlineProblem>,
    pub collecting: Option<Collecting>,
    /// This account was switched on here before, so there can be data online.
    pub known: bool,
}

impl OnlineState {
    /// For the overview of the settings.
    pub(crate) fn summary(&self, l: Language) -> &'static str {
        let trouble = |c: &Collecting| c.problem.is_some_and(OnlineProblem::needs_the_person);
        if self.collecting.as_ref().is_some_and(trouble) {
            return l.t("Braucht deine Erlaubnis", "Needs your permission");
        }
        match (self.sync, self.collecting.is_some()) {
            (true, true) => l.t("Beides an", "Both on"),
            (true, false) => l.t("Sync an", "Sync on"),
            (false, true) => l.t("Erfassung an", "Collection on"),
            (false, false) => l.t("Aus", "Off"),
        }
    }
}

impl OnlineProblem {
    fn needs_the_person(self) -> bool {
        matches!(self, Self::Reconnect | Self::OtherAccount)
    }
}

/// The services of the server, without knowing how they are reached.
#[derive(Clone, PartialEq)]
pub struct Online {
    pub state: OnlineState,
    /// Looks whether the server is there and what it does.
    pub look: EventHandler<()>,
    pub sync: EventHandler<bool>,
    pub collect: EventHandler<bool>,
    pub sync_now: EventHandler<()>,
    /// Deletes everything that the server has of this account.
    pub delete: EventHandler<()>,
}

fn at(l: Language, moment: Moment) -> String {
    format!("{}, {}", l.day(moment.date), moment.clock())
}

fn sync_hint(state: &OnlineState, l: Language) -> String {
    // Also says why it is off if that was not the person.
    let matters = |p: &OnlineProblem| state.sync || *p == OnlineProblem::StartedOver;
    if let Some(problem) = state.problem.filter(matters) {
        return problem.text(l).into();
    }
    if !state.sync {
        return String::new();
    }
    match state.synced {
        _ if state.busy => l.t("Wird abgeglichen …", "Syncing…").into(),
        Some(last) => format!(
            "{} {}",
            l.t("Zuletzt abgeglichen:", "Last synced:"),
            at(l, last)
        ),
        None => String::new(),
    }
}

fn collecting_hint(collecting: Option<Collecting>, l: Language) -> String {
    let Some(collecting) = collecting else {
        return String::new();
    };
    match (collecting.problem, collecting.last) {
        (Some(problem), _) => problem.text(l).into(),
        (None, Some(last)) => format!(
            "{} {}",
            l.t("Zuletzt geholt:", "Last collected:"),
            at(l, last)
        ),
        (None, None) => l
            .t(
                "Der Server beginnt in den nächsten Minuten.",
                "The server starts within the next minutes.",
            )
            .into(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Asked {
    Sync,
    Collect,
    Delete,
}

impl Asked {
    /// Title, explanation and the word on the button.
    fn texts(self, l: Language) -> [&'static str; 3] {
        match self {
            Self::Sync => [
                l.t("Sync einschalten?", "Turn on sync?"),
                l.t(
                    "Deine Rankings und Plays werden ab jetzt auf diesem Gerät gespeichert und auf den Analytify-Server kopiert, zusammen mit deiner Spotify-ID. Deine anderen Geräte bekommen sie, sobald du Sync auch dort einschaltest. Daten aus dem früheren Analytify kommen dazu. Alles bleibt, bis du es hier löschst.",
                    "From now on your rankings and plays are saved on this device and copied to the Analytify server, together with your Spotify ID. Your other devices receive them once you turn on sync there too. Data from the earlier Analytify is added. Everything stays until you delete it here.",
                ),
                l.t("Einschalten", "Turn on"),
            ],
            Self::Collect => [
                l.t("Automatisch erfassen?", "Collect automatically?"),
                l.t(
                    "Der Analytify-Server fragt Spotify jede Stunde nach deinen Rankings und zuletzt gehörten Songs und speichert sie, auch wenn die App geschlossen ist. Dafür fragt Spotify dich gleich nach einer eigenen Erlaubnis für den Server. Sie endet, wenn du das hier ausschaltest. Dieses Gerät speichert die Ergebnisse auch.",
                    "The Analytify server asks Spotify every hour for your rankings and recently played songs and saves them, also while the app is closed. Spotify will now ask you for a separate permission for the server. It ends when you turn this off here. This device saves the results too.",
                ),
                l.t("Weiter zu Spotify", "Continue to Spotify"),
            ],
            Self::Delete => [
                l.t("Online-Daten löschen?", "Delete online data?"),
                l.t(
                    "Der Server löscht alles, was er von diesem Konto hat, und hört auf zu erfassen. Sync geht auf allen Geräten aus. Was auf deinen Geräten gespeichert ist, bleibt dort.",
                    "The server deletes everything it has of this account and stops collecting. Sync turns off on all devices. What is saved on your devices stays there.",
                ),
                l.t("Löschen", "Delete"),
            ],
        }
    }
}

/// Sync between devices, and collecting while the app is closed. Both are off until someone turns
/// them on, and neither needs the other.
#[component]
pub fn SyncSettings(online: Online) -> Element {
    let l = use_ui().language();
    let mut asked = use_signal(|| None::<Asked>);
    let look = online.look;
    use_effect(move || look.call(()));
    let state = &online.state;
    let away = match state.reach {
        Reach::Ready => None,
        Reach::Checking => Some(l.t("Wird geprüft …", "Checking…")),
        Reach::Sample => Some(l.t(
            "Nur mit deiner eigenen Musik, nicht mit dem Beispiel.",
            "Only with your own music, not with the sample.",
        )),
        Reach::Away(problem) => Some(problem.text(l)),
    };
    // Whoever has it on can turn it off, whatever the server says.
    let locked = |on: bool| state.busy || (away.is_some() && !on);
    let hint = |on: bool, own: String| match away {
        Some(away) if own.is_empty() || !on => away.to_string(),
        _ => own,
    };
    let (sync, collect, sync_now, delete) =
        (online.sync, online.collect, online.sync_now, online.delete);
    let collecting = state.collecting;
    let again = collecting.is_some_and(|c| c.problem.is_some_and(OnlineProblem::needs_the_person));
    rsx! {
        Section { title: "Sync", scope: l.t("Dieses Gerät", "This device"),
            p {
                {l.t(
                    "Hält Rankings und Plays auf deinen Geräten gleich.",
                    "Keeps rankings and plays the same on your devices.",
                )}
            }
            Switch {
                label: l.t("Rankings und Plays abgleichen", "Sync rankings and plays"),
                hint: hint(state.sync, sync_hint(state, l)),
                checked: state.sync,
                disabled: locked(state.sync),
                onchange: move |on| if on { asked.set(Some(Asked::Sync)) } else { sync.call(false) },
            }
            if state.sync {
                div { class: "actions",
                    button {
                        r#type: "button",
                        disabled: state.busy,
                        onclick: move |_| sync_now.call(()),
                        {l.t("Jetzt abgleichen", "Sync now")}
                    }
                }
            }
        }
        Section { title: l.t("Automatische Erfassung", "Automatic collection"), scope: l.t("Mein Konto", "My account"),
            p {
                {l.t(
                    "Holt neue Ergebnisse, während die App geschlossen ist. Unabhängig vom Sync.",
                    "Collects new results while the app is closed. Independent of sync.",
                )}
            }
            Switch {
                label: l.t("Automatisch erfassen", "Collect automatically"),
                hint: hint(collecting.is_some(), collecting_hint(collecting, l)),
                checked: collecting.is_some(),
                disabled: locked(collecting.is_some()),
                onchange: move |on| if on { asked.set(Some(Asked::Collect)) } else { collect.call(false) },
            }
            if again {
                div { class: "actions",
                    button {
                        r#type: "button",
                        disabled: state.busy,
                        onclick: move |_| asked.set(Some(Asked::Collect)),
                        {l.t("Bei Spotify erlauben …", "Allow at Spotify…")}
                    }
                }
            }
        }
        if state.known {
            Section { title: l.t("Online gespeichert", "Saved online"), scope: l.t("Mein Konto", "My account"),
                p {
                    {l.t(
                        "Ausschalten löscht nichts. Das machst du hier.",
                        "Turning something off deletes nothing. You do that here.",
                    )}
                }
                div { class: "actions",
                    button {
                        r#type: "button",
                        disabled: state.busy,
                        onclick: move |_| asked.set(Some(Asked::Delete)),
                        {l.t("Online-Daten löschen …", "Delete online data…")}
                    }
                }
            }
        }
        if let Some(what) = asked() {
            for [title , text , action] in [what.texts(l)] {
                Confirm {
                    key: "{title}",
                    title,
                    text,
                    action,
                    onclose: move |()| asked.set(None),
                    onconfirm: move |()| match what {
                        Asked::Sync => sync.call(true),
                        Asked::Collect => collect.call(true),
                        Asked::Delete => delete.call(()),
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::Date;
    use std::collections::HashSet;

    fn noon() -> Moment {
        Moment::new(Date::new(2026, 5, 14), 12, 5)
    }

    fn collecting(problem: Option<OnlineProblem>, last: Option<Moment>) -> Option<Collecting> {
        Some(Collecting { last, problem })
    }

    #[test]
    fn every_problem_has_its_own_explanation() {
        use OnlineProblem::*;
        let all = [
            Offline,
            Missing,
            SignedOut,
            StartedOver,
            Reconnect,
            Denied,
            OtherAccount,
            TryLater,
            Full,
            Storage,
        ];
        let texts = [Language::De, Language::En].map(|l| all.map(|p| p.text(l)));
        let texts: HashSet<_> = texts.concat().into_iter().collect();
        assert_eq!(texts.len(), 20);
        assert!(texts.iter().all(|text| text.ends_with('.')));
    }

    #[test]
    fn the_overview_says_what_is_on_and_what_is_wrong() {
        let summary = |sync, collecting| {
            let state = OnlineState {
                sync,
                collecting,
                ..Default::default()
            };
            state.summary(Language::En)
        };
        let fine = collecting(None, None);
        assert_eq!(summary(false, None), "Off");
        assert_eq!(summary(true, None), "Sync on");
        assert_eq!(summary(false, fine), "Collection on");
        assert_eq!(summary(true, fine), "Both on");
        let passing = collecting(Some(OnlineProblem::TryLater), None);
        assert_eq!(summary(true, passing), "Both on");
        let over = collecting(Some(OnlineProblem::Reconnect), None);
        assert_eq!(summary(true, over), "Needs your permission");
    }

    #[test]
    fn the_switch_says_when_it_last_worked_or_why_not() {
        let l = Language::En;
        let mut state = OnlineState {
            synced: Some(noon()),
            ..Default::default()
        };
        assert_eq!(sync_hint(&state, l), "");
        state.sync = true;
        assert_eq!(sync_hint(&state, l), "Last synced: 14 May, 12:05");
        state.busy = true;
        assert_eq!(sync_hint(&state, l), "Syncing…");
        state.problem = Some(OnlineProblem::Offline);
        assert_eq!(sync_hint(&state, l), OnlineProblem::Offline.text(l));
        // The same problem of what is collected has nothing to do with this switch.
        state.sync = false;
        assert_eq!(sync_hint(&state, l), "");
        state.problem = Some(OnlineProblem::StartedOver);
        assert_eq!(sync_hint(&state, l), OnlineProblem::StartedOver.text(l));
        assert_eq!(collecting_hint(None, l), "");
        let hint = |problem, last| collecting_hint(collecting(problem, last), l);
        assert_eq!(hint(None, Some(noon())), "Last collected: 14 May, 12:05");
        assert!(hint(None, None).starts_with("The server starts"));
        let denied = OnlineProblem::Denied;
        assert_eq!(hint(Some(denied), Some(noon())), denied.text(l));
    }

    #[test]
    fn every_question_says_what_happens() {
        let all = [Asked::Sync, Asked::Collect, Asked::Delete];
        for l in [Language::De, Language::En] {
            let texts: HashSet<_> = all.iter().flat_map(|asked| asked.texts(l)).collect();
            assert_eq!(texts.len(), 9);
        }
    }
}
