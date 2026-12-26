use crate::{account::AccountPage, join::JoinPage};
use analytify_core::Source;
use analytify_league::{LeagueScreen, LeagueState};
use analytify_platform::{self as platform, Store};
use analytify_sample::{SampleSource, listened_leagues};
use analytify_ui::{
    Language, NoSettings, Palette, Preferences, Theme, ToastArea, provide_ui, use_lang,
};
use dioxus::prelude::*;

const PREFERENCES: &str = "preferences";
/// The first app starts in Spotify's green, this one has nothing to do with it.
pub const LOOK: Palette = Palette::Iris;

const STYLES: [&str; 3] = [
    analytify_ui::STYLE,
    analytify_league::STYLE,
    include_str!("../assets/app.css"),
];

fn saved_preferences() -> Preferences {
    let saved = platform::read(Store::Device, PREFERENCES);
    let mut prefs = saved.map_or_else(Preferences::default, |text| Preferences::parse(&text));
    // There is no way to choose colours here yet.
    prefs.palette = LOOK;
    prefs
}

/// Any other address leads to the league as well.
#[derive(Clone, PartialEq, Routable)]
pub enum Route {
    #[route("/")]
    League {},
    #[route("/account")]
    Account {},
    #[route("/join#:link")]
    Join { link: String },
    #[route("/:..path")]
    Elsewhere { path: Vec<String> },
}

#[component]
pub fn App() -> Element {
    let ui = provide_ui(
        saved_preferences,
        || Language::from_code(&platform::device_language()),
        platform::prefers_dark,
        || Source::new(SampleSource::default()),
    );
    use_context_provider(|| NoSettings);
    let state = LeagueState::provide();
    use_hook(|| {
        let mut dark = ui.system_dark;
        platform::on_dark_change(move |now| dark.set(now));
        let (leagues, songs) = listened_leagues();
        state.load(leagues, songs);
    });
    // The first run only reads, so that a visit without a change leaves nothing behind.
    let mut opened = use_signal(|| false);
    use_effect(move || {
        let text = ui.prefs.read().to_text();
        if *opened.peek() {
            let _ = platform::write(Store::Device, PREFERENCES, &text);
        }
        opened.set(true);
    });
    let prefs = ui.prefs.read();
    let theme = Theme::new(prefs.palette, prefs.active_background((ui.system_dark)()));
    use_effect(use_reactive!(|theme| platform::set_bar_color(
        &theme.page.css()
    )));
    rsx! {
        for (index , style) in STYLES.into_iter().enumerate() {
            style { key: "{index}", dangerous_inner_html: style }
        }
        div { class: "app", lang: ui.language().code(), style: theme.css(),
            Router::<Route> {}
            ToastArea {}
        }
    }
}

#[component]
fn Elsewhere(path: Vec<String>) -> Element {
    let _ = path;
    rsx! {
        League {}
    }
}

#[component]
fn Brand() -> Element {
    rsx! {
        header { class: "brand",
            Link { to: Route::League {}, strong { "Analytify League" } }
        }
    }
}

#[component]
fn Join(link: String) -> Element {
    rsx! {
        Brand {}
        main { class: "page",
            JoinPage { link }
        }
    }
}

#[component]
fn Account() -> Element {
    rsx! {
        Brand {}
        main { class: "page",
            AccountPage {}
        }
    }
}

#[component]
fn League() -> Element {
    let l = use_lang();
    rsx! {
        Brand {}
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
