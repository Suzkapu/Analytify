use crate::{
    account::{AccountSettings, Connection, SyncSettings},
    admin::AdminScreen,
    appearance::AppearanceSettings,
    device::{AccessibilitySettings, PrivacySettings},
    legal::LegalTopics,
    notifications::NotificationSettings,
};
use analytify_ui::{Glass, Icon, Language, Preferences, Symbol, TabTitle, use_ui};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Category {
    Appearance,
    Accessibility,
    Account,
    Sync,
    Notifications,
    Privacy,
    Legal,
    Admin,
}

impl Category {
    const ALL: [Self; 8] = [
        Self::Appearance,
        Self::Accessibility,
        Self::Account,
        Self::Sync,
        Self::Notifications,
        Self::Privacy,
        Self::Legal,
        Self::Admin,
    ];

    fn slug(self) -> &'static str {
        match self {
            Self::Appearance => "appearance",
            Self::Accessibility => "accessibility",
            Self::Account => "account",
            Self::Sync => "sync",
            Self::Notifications => "notifications",
            Self::Privacy => "privacy",
            Self::Legal => "legal",
            Self::Admin => "admin",
        }
    }

    fn find(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.slug() == slug)
    }

    fn icon(self) -> Icon {
        match self {
            Self::Appearance => Icon::Palette,
            Self::Accessibility => Icon::Eye,
            Self::Account => Icon::User,
            Self::Sync => Icon::Sync,
            Self::Notifications => Icon::Bell,
            Self::Privacy => Icon::Shield,
            Self::Legal => Icon::Book,
            Self::Admin => Icon::Settings,
        }
    }

    fn name(self, l: Language) -> &'static str {
        match self {
            Self::Appearance => l.t("Darstellung", "Appearance"),
            Self::Accessibility => l.t("Bedienungshilfen", "Accessibility"),
            Self::Account => l.t("Konto & Verbindungen", "Account & connections"),
            Self::Sync => l.t(
                "Sync & automatische Erfassung",
                "Sync & automatic collection",
            ),
            Self::Notifications => l.t("Benachrichtigungen", "Notifications"),
            Self::Privacy => l.t("Privatsphäre & Daten", "Privacy & data"),
            Self::Legal => l.t("Rechtliches & Datenschutz", "Legal & Privacy"),
            Self::Admin => l.t("Administration", "Admin settings"),
        }
    }

    /// The current value where there is one, otherwise a short description.
    fn summary(self, prefs: &Preferences, connection: &Connection, l: Language) -> String {
        match self {
            Self::Appearance => {
                format!("{}, {}", prefs.palette.name(), prefs.background.name())
            }
            Self::Accessibility => {
                let motion = if prefs.less_motion {
                    l.t("Weniger Bewegung", "Less motion")
                } else {
                    l.t("Bewegung wie am Gerät", "Motion follows the device")
                };
                let glass = match prefs.glass {
                    Glass::Full => l.t("volles Glas", "full glass"),
                    Glass::Soft => l.t("wenig Glas", "soft glass"),
                    Glass::Off => l.t("kein Glas", "no glass"),
                };
                format!("{motion}, {glass}")
            }
            Self::Account => connection.name(l).to_string(),
            Self::Sync => l.t("Beides aus", "Both off").to_string(),
            Self::Notifications => l
                .t("Aus auf diesem Gerät", "Off on this device")
                .to_string(),
            Self::Privacy => l
                .t(
                    "Gespeichertes ansehen und löschen",
                    "See and delete what is saved",
                )
                .to_string(),
            Self::Legal => l
                .t(
                    "Datenschutz, Bedingungen, Quellcode",
                    "Privacy, terms, source code",
                )
                .to_string(),
            Self::Admin => l.t("Ganzer Dienst", "Entire service").to_string(),
        }
    }
}

/// All settings. Without a category it shows the overview.
#[component]
pub fn SettingsScreen(category: Option<String>, connection: Connection) -> Element {
    let ui = use_ui();
    let l = ui.language();
    // Administration exists only where the service confirmed the role.
    let is_admin = ui.source.read().capabilities().online;
    let open = category
        .as_deref()
        .and_then(Category::find)
        .filter(|c| *c != Category::Admin || is_admin);
    let prefs = ui.prefs.read().clone();
    let mut about = vec![Category::Legal];
    if is_admin {
        about.push(Category::Admin);
    }
    let groups = [
        (
            l.t("Dieses Gerät", "This device"),
            vec![Category::Appearance, Category::Accessibility],
        ),
        (
            l.t("Konto & Dienste", "Account & services"),
            vec![
                Category::Account,
                Category::Sync,
                Category::Notifications,
                Category::Privacy,
            ],
        ),
        (
            if is_admin {
                l.t(
                    "Informationen & Administration",
                    "Information & administration",
                )
            } else {
                l.t("Informationen", "Information")
            },
            about,
        ),
    ];

    let Some(open) = open else {
        return rsx! {
            TabTitle { text: "{l.t(\"Einstellungen\", \"Settings\")} · Analytify" }
            h1 { {l.t("Einstellungen", "Settings")} }
            div { class: "setting-groups",
                for (name, items) in groups {
                    section { key: "{name}",
                        h2 { "{name}" }
                        div { class: "setting-tiles", "data-count": "{items.len()}",
                            for item in items.iter().copied() {
                                Link {
                                    key: "{item.slug()}",
                                    class: "setting-tile",
                                    to: "/settings/{item.slug()}",
                                    Symbol { icon: item.icon() }
                                    strong { "{item.name(l)}" }
                                    small { "{item.summary(&prefs, &connection, l)}" }
                                }
                            }
                        }
                    }
                }
            }
        };
    };

    rsx! {
        TabTitle { text: "{open.name(l)} · Analytify" }
        div { class: "settings",
            nav { class: "setting-list", "aria-label": l.t("Einstellungen", "Settings"),
                for (name, items) in groups {
                    h3 { key: "{name}", "{name}" }
                    for item in items.iter().copied() {
                        Link {
                            key: "{item.slug()}",
                            to: "/settings/{item.slug()}",
                            "aria-current": if item == open { "page" },
                            Symbol { icon: item.icon() }
                            "{item.name(l)}"
                        }
                    }
                }
            }
            div { class: "setting-page",
                h1 { "{open.name(l)}" }
                match open {
                    Category::Appearance => rsx! { AppearanceSettings {} },
                    Category::Accessibility => rsx! { AccessibilitySettings {} },
                    Category::Account => rsx! { AccountSettings { connection } },
                    Category::Sync => rsx! { SyncSettings {} },
                    Category::Notifications => rsx! { NotificationSettings {} },
                    Category::Privacy => rsx! { PrivacySettings { connection } },
                    Category::Legal => rsx! { LegalTopics {} },
                    Category::Admin => rsx! { AdminScreen {} },
                }
            }
        }
    }
}

/// One group of settings with its scope.
#[component]
pub fn Section(title: String, #[props(default)] scope: String, children: Element) -> Element {
    rsx! {
        section { class: "panel stack",
            div {
                h2 { "{title}" }
                if !scope.is_empty() {
                    small { "{scope}" }
                }
            }
            {children}
        }
    }
}
