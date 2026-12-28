use crate::{
    app::WithSession,
    provider,
    session::{Phase, Session},
    shell::Shell,
};
use analytify_auth::{LoginScreen, SetupScreen};
use analytify_compare::{CompareScreen, CompareState};
use analytify_history::HistoryScreen;
use analytify_league::LeagueScreen;
use analytify_platform as platform;
use analytify_playlists::{LibraryScreen, PlaylistScreen};
use analytify_settings::{AdminState, LegalScreen, LicencesScreen, SettingsScreen};
use analytify_social::{FriendsScreen, Item, SharingScreen, SocialState};
use analytify_stats::StatsScreen;
use analytify_ui::{
    Feature, Icon, Link, Notice, Symbol, go_back, leave_page, open_page, replace_page, use_lang,
    use_ui,
};
use dioxus::prelude::*;

#[derive(Clone, PartialEq, Debug, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(WithSession)]
        #[route("/")]
        Home {},
        #[route("/setup")]
        Setup {},
        #[route("/callback")]
        Callback {},
        #[route("/legal?:topic")]
        Legal { topic: String },
        #[route("/legal/licences")]
        Licences {},
        #[layout(Shell)]
            #[route("/stats?:open")]
            Stats { open: String },
            #[route("/history?:open")]
            History { open: String },
            #[route("/playlists")]
            Playlists {},
            #[route("/playlists/:id")]
            Playlist { id: String },
            #[route("/compare")]
            Compare {},
            #[route("/friends")]
            Friends {},
            #[route("/sharing")]
            Sharing {},
            #[route("/league")]
            League {},
            #[route("/settings")]
            SettingsHome {},
            #[route("/settings/:category?:topic")]
            Settings { category: String, topic: String },
            #[route("/:..path")]
            Missing { path: Vec<String> },
}

impl Route {
    /// Whether the page stands below the bar with the navigation, once someone is signed in.
    pub fn belongs_to_shell(&self) -> bool {
        !matches!(
            self,
            Self::Home {}
                | Self::Setup {}
                | Self::Callback {}
                | Self::Legal { .. }
                | Self::Licences {}
        )
    }
}

/// Login. Someone who is already signed in goes straight to Stats.
#[component]
fn Home() -> Element {
    let session = use_context::<Session>();
    let signed_in = matches!((session.phase)(), Phase::Sample | Phase::Spotify);
    use_effect(move || {
        if matches!((session.phase)(), Phase::Sample | Phase::Spotify) {
            replace_page("/stats");
        }
    });
    if signed_in {
        return rsx! {};
    }
    rsx! {
        Login {}
    }
}

/// Login in place of a protected page. The address stays, so signing in leads back to it.
#[component]
pub fn Login() -> Element {
    let session = use_context::<Session>();
    let problem = match (session.phase)() {
        Phase::Checking => {
            return rsx! {
                Checking {}
            };
        }
        Phase::SignedOut(problem) => problem,
        _ => None,
    };
    let client = provider::saved_client_id();
    rsx! {
        LoginScreen {
            problem,
            connectable: provider::AVAILABLE,
            returning: client.is_some(),
            onreconnect: move |()| session.connect(client.as_deref().unwrap_or_default()),
            onsample: move |()| session.open_sample(),
        }
    }
}

#[component]
fn Checking() -> Element {
    let l = use_lang();
    rsx! {
        main { class: "login",
            p { role: "status", {l.t("Dein Konto wird geprüft …", "Checking your account…")} }
        }
    }
}

#[component]
fn Callback() -> Element {
    rsx! {
        Checking {}
    }
}

#[component]
fn Setup() -> Element {
    let session = use_context::<Session>();
    if !provider::AVAILABLE {
        return rsx! {
            Login {}
        };
    }
    let problem = match (session.phase)() {
        Phase::SignedOut(problem) => problem,
        _ => None,
    };
    let draft = Some(provider::draft())
        .filter(|draft| !draft.is_empty())
        .or_else(provider::saved_client_id);
    rsx! {
        SetupScreen {
            redirect: provider::redirect_address(),
            draft: draft.unwrap_or_default(),
            problem,
            ondraft: |text: String| provider::save_draft(&text),
            valid: |id: String| provider::is_client_id(&id),
            onconnect: move |id: String| session.connect(&id),
        }
    }
}

#[component]
fn Legal(topic: String) -> Element {
    rsx! {
        Aside { LegalScreen { topic } }
    }
}

#[component]
fn Licences() -> Element {
    #[cfg(feature = "native")]
    let text = Some(include_str!("../public/licences.txt").trim_start_matches('\u{feff}'));
    #[cfg(not(feature = "native"))]
    let text = None;
    rsx! {
        Aside { LicencesScreen { text } }
    }
}

/// A page outside the tabs, with a way back.
#[component]
fn Aside(children: Element) -> Element {
    let l = use_lang();
    rsx! {
        header { class: "setup-bar",
            button { class: "plain", r#type: "button", onclick: move |_| leave_page("/"),
                Symbol { icon: Icon::Back }
                {l.t("Zurück", "Back")}
            }
        }
        main { class: "page centred", {children} }
    }
}

/// Keeps the open item in the address. Browser Back therefore closes the details first.
fn use_open_item(path: &'static str, open: &str) -> (Option<String>, EventHandler<Option<String>>) {
    let mut opened_here = use_signal(|| false);
    let selected = (!open.is_empty()).then(|| open.to_string());
    let was_open = selected.is_some();
    let onselect = use_callback(move |item: Option<String>| match item {
        Some(id) if was_open => replace_page(format!("{path}?open={id}")),
        Some(id) => {
            opened_here.set(true);
            open_page(format!("{path}?open={id}"));
        }
        None if !was_open => {}
        // Also after Back and Forward in the browser: the list still comes right before.
        None if opened_here() => go_back(),
        None => replace_page(path),
    });
    (selected, onselect)
}

#[component]
fn Stats(open: String) -> Element {
    let (selected, onselect) = use_open_item("/stats", &open);
    rsx! {
        StatsScreen { selected, onselect }
    }
}

#[component]
fn History(open: String) -> Element {
    let (selected, onselect) = use_open_item("/history", &open);
    rsx! {
        HistoryScreen { selected, onselect }
    }
}

/// Shows a page only if the current source supports it. The address alone never opens it.
#[component]
fn Only(feature: Feature, children: Element) -> Element {
    let ui = use_ui();
    let l = ui.language();
    if feature.available(ui.source.read().capabilities()) {
        return children;
    }
    rsx! {
        Notice {
            page: true,
            title: l.t("Mit dieser Verbindung nicht verfügbar", "Not available with this connection"),
            text: l.t(
                "Spotify erlaubt diese Auswertung nicht, oder es gibt sie für echte Konten noch nicht.",
                "Spotify does not allow this, or it does not exist for real accounts yet.",
            ),
            Link { class: "button primary", to: "/stats", {l.t("Zu den Stats", "Go to Stats")} }
        }
    }
}

#[component]
fn Playlists() -> Element {
    rsx! {
        Only { feature: Feature::Playlists, LibraryScreen {} }
    }
}

#[component]
fn Playlist(id: String) -> Element {
    let l = use_lang();
    let compare = use_context::<CompareState>();
    let social = use_context::<SocialState>();
    rsx! {
        Only { feature: Feature::Playlists,
            PlaylistScreen {
                id,
                oncompare: move |playlist| {
                    compare.start_with(playlist);
                    open_page("/compare");
                },
                onshare: move |playlist: analytify_core::Playlist| {
                    social
                        .share(Item::Playlist {
                            name: l.playlist(&playlist),
                            id: playlist.id,
                        });
                    open_page("/sharing");
                },
            }
        }
    }
}

#[component]
fn Compare() -> Element {
    rsx! {
        Only { feature: Feature::Compare, CompareScreen {} }
    }
}

#[component]
fn Friends() -> Element {
    let admin = use_context::<AdminState>();
    rsx! {
        Only { feature: Feature::Friends,
            FriendsScreen {
                invite_link: platform::origin(),
                onreport: move |(name, text)| admin.report(name, text),
            }
        }
    }
}

#[component]
fn Sharing() -> Element {
    rsx! {
        Only { feature: Feature::Sharing, SharingScreen {} }
    }
}

#[component]
fn League() -> Element {
    let admin = use_context::<AdminState>();
    rsx! {
        Only { feature: Feature::League,
            LeagueScreen { open: (admin.leagues_open)(), invite_link: platform::origin() }
        }
    }
}

#[component]
fn SettingsHome() -> Element {
    let session = use_context::<Session>();
    rsx! {
        SettingsScreen {
            category: None,
            connection: session.connection(),
            saved: session.saved_data(),
            online: session.online(),
        }
    }
}

#[component]
fn Settings(category: String, topic: String) -> Element {
    let session = use_context::<Session>();
    rsx! {
        SettingsScreen {
            category,
            topic,
            connection: session.connection(),
            saved: session.saved_data(),
            online: session.online(),
        }
    }
}

#[component]
fn Missing(path: Vec<String>) -> Element {
    let l = use_lang();
    rsx! {
        Notice {
            page: true,
            title: l.t("Diese Seite gibt es nicht", "This page does not exist"),
            text: "/{path.join(\"/\")}",
            Link { class: "button primary", to: "/stats", {l.t("Zu den Stats", "Go to Stats")} }
        }
    }
}
