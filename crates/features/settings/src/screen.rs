use crate::{
    account::{AccountSettings, Connection},
    admin::AdminScreen,
    appearance::{AppearanceSettings, GlassSettings},
    device::{AccessibilitySettings, PrivacySettings},
    legal::LegalTopics,
    navigation::NavigationSettings,
    notifications::NotificationSettings,
    online::{Online, OnlineState, SyncSettings},
    saved::SavedData,
    tiles::{Tile, Tiles},
};
use analytify_ui::{Icon, Language, Link, Preferences, Symbol, TabTitle, TextSize, use_ui};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Category {
    Appearance,
    Navigation,
    Accessibility,
    Account,
    Sync,
    Notifications,
    Privacy,
    Legal,
    Admin,
}

impl Category {
    const ALL: [Self; 9] = [
        Self::Appearance,
        Self::Navigation,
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
            Self::Navigation => "navigation",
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

    /// Accessibility leads to the glass alone, without the rest of Appearance.
    fn shows_only_glass(self, topic: &str) -> bool {
        self == Self::Appearance && topic == GLASS
    }

    fn icon(self) -> Icon {
        match self {
            Self::Appearance => Icon::Palette,
            Self::Navigation => Icon::Menu,
            Self::Accessibility => Icon::Accessible,
            Self::Account => Icon::User,
            Self::Sync => Icon::Refresh,
            Self::Notifications => Icon::Bell,
            Self::Privacy => Icon::Shield,
            Self::Legal => Icon::Document,
            Self::Admin => Icon::Sliders,
        }
    }

    fn name(self, l: Language) -> &'static str {
        match self {
            Self::Appearance => l.t("Darstellung", "Appearance"),
            Self::Navigation => "Navigation",
            Self::Accessibility => l.t("Barrierefreiheit", "Accessibility"),
            Self::Account => l.t("Konto & Verbindungen", "Account & connections"),
            Self::Sync => l.t("Sync & Erfassung", "Sync & automatic collection"),
            Self::Notifications => l.t("Benachrichtigungen", "Notifications"),
            Self::Privacy => l.t("Datenschutz & Daten", "Privacy & data"),
            Self::Legal => l.t("Rechtliches", "Legal & Privacy"),
            Self::Admin => l.t("Admin-Einstellungen", "Admin settings"),
        }
    }

    /// The current value where there is one, otherwise a short description. `account` names the
    /// connected service.
    fn summary(
        self,
        prefs: &Preferences,
        account: &str,
        online: &OnlineState,
        l: Language,
    ) -> String {
        match self {
            Self::Appearance => {
                format!("{}, {}", prefs.palette.name(), prefs.background.name())
            }
            Self::Navigation => l.t("Untere Leiste & Tabs", "Bottom bar & tabs").to_string(),
            Self::Accessibility => {
                let untouched = !prefs.less_motion && prefs.text_size == TextSize::Normal;
                if untouched {
                    l.t("Systemvorgaben", "System defaults").to_string()
                } else {
                    l.t("Angepasst", "Customised").to_string()
                }
            }
            Self::Account => account.to_string(),
            Self::Sync => online.summary(l).to_string(),
            Self::Notifications => l
                .t("Auf diesem Gerät aus", "Off on this device")
                .to_string(),
            Self::Privacy => l.t("Ansehen und löschen", "See and delete").to_string(),
            Self::Legal => l
                .t("Bedingungen & Lizenzen", "Terms & licences")
                .to_string(),
            Self::Admin => l.t("Gesamter Dienst", "Entire service").to_string(),
        }
    }
}

/// The part of Appearance that Accessibility leads to.
const GLASS: &str = "glass";

/// All settings. Without a category it shows the overview.
#[component]
pub fn SettingsScreen(
    category: Option<String>,
    /// The open question under Legal, or [`GLASS`] under Appearance.
    #[props(default)]
    topic: String,
    connection: Connection,
    saved: SavedData,
    online: Online,
) -> Element {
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
            l.t("Auf diesem Gerät", "This device"),
            vec![
                Category::Appearance,
                Category::Navigation,
                Category::Accessibility,
            ],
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
                l.t("Information & Verwaltung", "Information & administration")
            } else {
                "Information"
            },
            about,
        ),
    ];

    let only_glass = open.is_some_and(|c| c.shows_only_glass(&topic));

    let Some(open) = open else {
        return rsx! {
            TabTitle { text: "{l.t(\"Einstellungen\", \"Settings\")} · Analytify" }
            h1 { {l.t("Einstellungen", "Settings")} }
            div { class: "setting-groups",
                for (name, items) in groups {
                    section { key: "{name}",
                        h2 { "{name}" }
                        Tiles { low: true,
                            tiles: items
                                .into_iter()
                                .map(|item| Tile {
                                    to: format!("/settings/{}", item.slug()),
                                    icon: item.icon(),
                                    name: item.name(l),
                                    text: item.summary(&prefs, connection.name(l), &online.state, l),
                                })
                                .collect::<Vec<_>>(),
                        }
                    }
                }
            }
        };
    };

    let title = if only_glass {
        l.t("Glas", "Glass")
    } else {
        open.name(l)
    };
    rsx! {
        TabTitle { text: "{title} · Analytify" }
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
                h1 { "{title}" }
                match open {
                    Category::Appearance if only_glass => rsx! { GlassSettings {} },
                    Category::Appearance => rsx! { AppearanceSettings {} },
                    Category::Navigation => rsx! { NavigationSettings {} },
                    Category::Accessibility => rsx! { AccessibilitySettings {} },
                    Category::Account => rsx! { AccountSettings { connection } },
                    Category::Sync => rsx! { SyncSettings { online } },
                    Category::Notifications => rsx! { NotificationSettings {} },
                    Category::Privacy => rsx! { PrivacySettings { connection, saved } },
                    Category::Legal => rsx! { LegalTopics { path: "/settings/legal", topic } },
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

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_ui::Glass;

    #[test]
    fn categories_have_the_short_names_of_the_design() {
        assert_eq!(
            Category::ALL.map(|c| c.name(Language::En)),
            [
                "Appearance",
                "Navigation",
                "Accessibility",
                "Account & connections",
                "Sync & automatic collection",
                "Notifications",
                "Privacy & data",
                "Legal & Privacy",
                "Admin settings",
            ]
        );
    }

    #[test]
    fn every_category_has_its_own_address() {
        assert_eq!(Category::find("navigation"), Some(Category::Navigation));
        for category in Category::ALL {
            assert_eq!(Category::find(category.slug()), Some(category));
        }
        assert_eq!(Category::find("nothing"), None);
    }

    #[test]
    fn only_appearance_can_show_the_glass_alone() {
        assert!(Category::Appearance.shows_only_glass("glass"));
        assert!(!Category::Appearance.shows_only_glass(""));
        assert!(!Category::Legal.shows_only_glass("glass"));
    }

    #[test]
    fn tiles_show_the_current_value() {
        let summary = |c: Category, prefs: &Preferences| {
            c.summary(prefs, "Spotify", &OnlineState::default(), Language::En)
        };
        let prefs = Preferences::default();
        assert_eq!(summary(Category::Appearance, &prefs), "Spotify, Dark");
        assert_eq!(summary(Category::Account, &prefs), "Spotify");
        assert_eq!(summary(Category::Sync, &prefs), "Off");
        assert_eq!(summary(Category::Accessibility, &prefs), "System defaults");
    }

    #[test]
    fn any_change_to_accessibility_is_noticed() {
        let changes: [fn(&mut Preferences); 2] =
            [|p| p.less_motion = true, |p| p.text_size = TextSize::Large];
        for change in changes {
            let mut prefs = Preferences::default();
            change(&mut prefs);
            let text = Category::Accessibility.summary(
                &prefs,
                "Spotify",
                &OnlineState::default(),
                Language::En,
            );
            assert_eq!(text, "Customised");
        }
        // Glass is chosen under Appearance.
        let prefs = Preferences {
            glass: Glass::Off,
            ..Default::default()
        };
        let text = Category::Accessibility.summary(
            &prefs,
            "Spotify",
            &OnlineState::default(),
            Language::En,
        );
        assert_eq!(text, "System defaults");
    }
}
