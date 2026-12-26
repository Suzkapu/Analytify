use crate::{
    account::message,
    app::Route,
    board::{self, Board},
    join::{Problem, Waiting},
    server::{self, Fault},
};
use analytify_core::Track;
use analytify_league::{LeagueScreen, RoundOfWeek};
use analytify_platform as platform;
use analytify_ui::{Feature, Notice, PageHead, use_lang, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

/// The real league for its members. Everyone else sees how it looks with invented people.
#[component]
pub fn LeaguePage() -> Element {
    let mut loaded = use_resource(board::load);
    let answer = loaded.read().clone();
    rsx! {
        match answer {
            None => rsx! {
                main { class: "page", Waiting {} }
            },
            Some(Err(Fault::SignedOut)) => rsx! { Sample {} },
            Some(Err(fault)) => rsx! {
                main { class: "page",
                    Problem { fault, onretry: move |()| loaded.restart() }
                }
            },
            Some(Ok(board)) => rsx! {
                Real { board, onchange: move |()| loaded.restart() }
            },
        }
    }
}

#[component]
fn Sample() -> Element {
    let l = use_lang();
    rsx! {
        p { class: "sample-note",
            {l.t(
                "Beispiel, alles erfunden. Plays aus Spotify und ohne bekannten Dienst zählen nicht.",
                "Sample, all invented. Plays from Spotify and without a known service don’t count.",
            )}
            " "
            Link { to: Route::Account {}, {l.t("Dein Konto", "Your account")} }
        }
        main { class: "page",
            LeagueScreen { open: true, invite_link: platform::origin() }
        }
    }
}

#[component]
fn Real(board: Board, onchange: EventHandler<()>) -> Element {
    let ui = use_ui();
    let l = ui.language();
    let Board {
        league,
        today,
        songs,
    } = board;
    let alone = league.members.len() < 2;
    let silent = songs.is_empty();
    let pick = move |track: Rc<Track>| async move {
        match server::pick(&track.id).await {
            Ok(()) => ui.say(l.t("Dein Pick ist dabei", "Your pick is in")),
            Err(fault) => ui.say(message(fault, l)),
        }
        // Someone else may have changed something, too.
        onchange.call(());
    };
    rsx! {
        p { class: "sample-note",
            Link { to: Route::Account {}, {l.t("Dein Konto und alle Mitglieder", "Your account and all members")} }
        }
        main { class: "page",
            PageHead { feature: Feature::League }
            if alone {
                Notice {
                    title: l.t("Noch ist niemand außer dir dabei", "Nobody but you is here yet"),
                    text: l.t(
                        "Sobald noch jemand mitmacht, kannst du einen Song auswählen.",
                        "You can choose a song as soon as someone else takes part.",
                    ),
                    Link { to: Route::Account {}, {l.t("Zu den Mitgliedern", "Go to the members")} }
                }
            } else if silent {
                Notice {
                    title: l.t("Von dir ist noch kein Song angekommen", "No song from you has arrived yet"),
                    text: l.t(
                        "Du empfiehlst Songs, die du selbst gehört hast. Dafür brauchst du einen Scrobbler.",
                        "You recommend songs that you listened to yourself. You need a scrobbler for that.",
                    ),
                    Link { to: Route::Account {}, {l.t("Scrobbler verbinden", "Connect a scrobbler")} }
                }
            }
            RoundOfWeek { league, today, open: !alone && !silent, songs, onpick: pick }
        }
    }
}
