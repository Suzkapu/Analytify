//! The screens next to the sketches on the Figma page “01 · Sketches”. Where a sketch and
//! `docs/explanation/design.md` differ, these tests follow the document.

mod frame;
#[cfg_attr(any(feature = "native", not(feature = "spotify")), allow(dead_code))]
pub mod office;
mod page;
mod privacy;
mod sync;
// An app would ask the real Spotify.
#[cfg(all(feature = "spotify", not(feature = "native")))]
mod session;

use analytify_ui::{Density, Feature, NoSettings, PerRow, Preferences, SettingsLink};
use dioxus::prelude::*;
use page::{open, open_signed_out, open_with};

const PAGES: [&str; 7] = [
    "/stats",
    "/history",
    "/playlists",
    "/friends",
    "/sharing",
    "/compare",
    "/league",
];

fn compact(prefs: &mut Preferences) {
    prefs.density = Density::Compact;
}

// Shell

#[test]
fn desktop_tabs_have_full_names_and_no_icons() {
    let page = open("/stats");
    assert_eq!(
        page.texts(".tabs .destination"),
        [
            "Stats",
            "Verlauf",
            "Playlists",
            "Freunde 1",
            "Freigaben 1",
            "Vergleich",
            "Song League 1"
        ]
    );
    assert!(page.all(".tabs svg").is_empty());
}

#[test]
fn phone_bar_keeps_its_icons() {
    let page = open("/stats");
    assert_eq!(
        page.texts(".bottom .destination"),
        ["Stats", "Verlauf", "Playlists", "Freunde 1", "Mehr 2"]
    );
    assert_eq!(page.all(".bottom .destination .icon").len(), 5);
}

#[test]
fn phone_bar_shows_only_what_was_chosen() {
    let page = open_with("/stats", |prefs| {
        prefs.outside_bar = vec![
            Feature::History,
            Feature::Friends,
            Feature::Sharing,
            Feature::Compare,
        ];
    });
    assert_eq!(
        page.texts(".bottom .destination"),
        ["Stats", "Playlists", "Liga 1", "Mehr 2"]
    );
}

#[test]
fn navigation_settings_say_what_is_in_the_bar_and_what_is_under_more() {
    let page = open("/settings/navigation");
    let phone = page.one(".bar-choice");
    assert_eq!(phone.texts("h3"), ["In der Leiste", "Unter „Mehr“"]);
    assert_eq!(
        phone.texts("ol li"),
        ["Stats", "Verlauf", "Playlists", "Freunde"]
    );
    assert_eq!(
        phone.texts("ul li"),
        [
            "Freigaben Hinzufügen",
            "Vergleich Hinzufügen",
            "Song League Hinzufügen"
        ]
    );
    // The same symbols as in the bar itself.
    let drawn = |selector: &str| -> Vec<String> {
        let icons = page.all(selector);
        icons.iter().map(|i| i.get("d").to_string()).collect()
    };
    assert_eq!(
        drawn(".bar-choice ol .sign path")[..],
        drawn(".bottom .destination path")[..4]
    );
    let labels: Vec<_> = phone.all("ol li")[1]
        .all("button")
        .iter()
        .map(|b| b.get("aria-label"))
        .collect();
    assert_eq!(
        labels,
        [
            "Verlauf: nach oben",
            "Verlauf: nach unten",
            "Verlauf: aus der Leiste nehmen"
        ]
    );
    let add = phone.all("ul button")[0];
    assert_eq!(add.get("aria-label"), "Freigaben: Hinzufügen");
    assert_eq!(add.get("disabled"), "true");
    assert!(phone.text().contains("Die Leiste ist voll."));
}

#[test]
fn a_bar_with_room_takes_more_and_keeps_its_last_destination() {
    let page = open_with("/settings/navigation", |prefs| {
        prefs.outside_bar = Feature::ALL[1..].to_vec();
    });
    let phone = page.one(".bar-choice");
    assert_eq!(phone.all("ul button")[0].get("disabled"), "false");
    assert!(!phone.text().contains("Die Leiste ist voll."));
    let last = phone.all("ol button");
    assert!(last.iter().all(|b| b.get("disabled") == "true"));
}

#[test]
fn the_bars_have_their_own_place_in_the_settings() {
    let page = open("/settings/navigation");
    assert_eq!(page.one("h1").text(), "Navigation");
    assert_eq!(
        page.texts(".setting-page h2"),
        ["Leiste unten am Handy", "Tabs oben in breiten Fenstern"]
    );
    // There and nowhere else.
    assert!(open("/settings/appearance").all(".order").is_empty());
    let page = open("/settings");
    let tile = page.all(".setting-tile")[1];
    assert_eq!(tile.text(), "Navigation Untere Leiste & Tabs");
}

#[test]
fn settings_open_with_a_gear_and_not_with_the_sliders_of_administration() {
    let page = open("/settings");
    let gear = page.one(".top-end path").get("d").to_string();
    let tiles = page.all(".setting-tile");
    let admin = tiles.last().expect("administration");
    assert!(admin.text().starts_with("Admin-Einstellungen"));
    assert_ne!(admin.all("path")[0].get("d"), gear);
}

#[test]
fn headings_name_the_page_in_full() {
    assert_eq!(open("/history").one("h1").text(), "Hörverlauf");
    assert_eq!(open("/compare").one("h1").text(), "Playlists vergleichen");
}

#[test]
fn heading_actions_are_round_and_end_with_view_and_bell() {
    for path in PAGES {
        let page = open(path);
        let actions = page.all(".page-head .actions button");
        for action in &actions {
            assert!(action.get("class").contains("icon-button"), "{path}");
            assert!(!action.get("aria-label").is_empty(), "{path}");
        }
        let labels: Vec<_> = actions.iter().map(|a| a.get("aria-label")).collect();
        let [.., view, bell] = labels[..] else {
            panic!("{path}: {labels:?}")
        };
        assert_eq!(view, "Ansicht", "{path}");
        assert!(bell.starts_with("Hinweise für"), "{path}");
    }
}

// 01 Login

#[test]
fn login_offers_connect_then_appearance() {
    let page = open_signed_out("/");
    let card = page.one(".login-card");
    assert!(
        card.text()
            .contains("Entdecke deine Top-Songs, deinen Hörverlauf und deine Playlists.")
    );
    assert_eq!(card.texts(".button.primary"), ["Mit Spotify verbinden"]);
    assert_eq!(card.texts("button.look"), ["Darstellung"]);
    assert_eq!(card.all(".look svg").len(), 1);
    assert_eq!(
        card.texts(".login-links .quiet"),
        [
            "Mit Beispieldaten ausprobieren",
            "Rechtliches & Datenschutz"
        ]
    );
}

// 02 and 14 Stats

#[test]
fn stats_starts_without_a_selection() {
    let page = open("/stats");
    assert!(page.all(".details").is_empty());
    assert!(page.all(".item.active").is_empty());
}

#[test]
fn stats_reads_category_then_dates_then_search_then_ranking() {
    let page = open("/stats");
    let order = [
        page.place(".segmented.wide"),
        page.place(".choices"),
        page.place(".search"),
        page.place(".ranking"),
    ];
    assert!(order.is_sorted(), "{order:?}");
    assert_eq!(
        page.texts(".choices button"),
        ["4 Wochen", "14. Mai", "Vergleich"]
    );
}

#[test]
fn song_details_put_the_graph_on_a_card() {
    let page = open("/stats?open=track-1");
    assert_eq!(page.one(".details h2").text(), "Ausgewählter Song");
    let card = page.one(".details .chart-card");
    assert_eq!(card.one("h3").text(), "Rangverlauf");
    assert_eq!(card.all(".rank-chart").len(), 1);
}

// 03 History

#[test]
fn history_shows_the_week_above_search_and_plays() {
    let page = open("/history");
    let week = page.one(".week-strip");
    assert_eq!(week.all(".week-day").len(), 7);
    let latest = week.all(".week-day")[3];
    assert_eq!(latest.text(), "Do 14");
    let order = [
        page.place(".week-strip"),
        page.place(".search"),
        page.place(".plays"),
    ];
    assert!(order.is_sorted(), "{order:?}");
}

// 04, 11, 15 and 16 Playlists

#[test]
fn liked_songs_stand_alone_above_the_filter() {
    let page = open("/playlists");
    assert!(page.one(".liked").text().starts_with("Lieblingssongs"));
    assert!(page.place(".liked") < page.place(".library-bar"));
    assert!(!page.one(".collection").text().contains("Lieblingssongs"));
}

#[test]
fn library_bar_names_filter_count_and_order() {
    let bar = open("/playlists");
    let bar = bar.one(".library-bar");
    assert_eq!(bar.text(), "Alle Playlists 9 Playlists Eigene");
}

#[test]
fn compact_playlists_are_rows_in_one_panel() {
    let page = open_with("/playlists", compact);
    assert_eq!(page.all(".collection.rows").len(), 1);
    assert_eq!(page.all(".collection.rows .item").len(), 9);
}

#[test]
fn the_first_place_stands_out_only_when_it_should() {
    for density in [Density::Normal, Density::Compact] {
        for highlight in [true, false] {
            let page = open_with("/stats", |prefs| {
                prefs.density = density;
                prefs.highlight_first = highlight;
            });
            let first = page.all(".ranking .item.first").len();
            assert_eq!(first, usize::from(highlight), "{density:?}");
            assert!(page.one(".ranking").text().contains("Aurora, Slowly"));
        }
    }
}

#[test]
fn appearance_offers_cards_in_a_row_and_the_first_place() {
    let page = open_with("/settings/appearance", |prefs| {
        prefs.per_row = PerRow::Four;
    });
    let group = page.all(".segmented");
    let group = group
        .iter()
        .find(|g| g.get("aria-label") == "Karten pro Zeile am Handy")
        .expect("a choice of cards in a row");
    assert_eq!(group.texts("button"), ["Auto", "2", "3", "4", "5"]);
    let switches = page.texts("button.switch-row");
    assert!(switches.contains(&"Platz 1 hervorheben Stats".to_string()));
}

// 05 Friends

#[test]
fn add_friend_stands_beside_the_contact_count() {
    let page = open("/friends");
    let head = page.one(".contacts .panel-head");
    assert_eq!(head.one("h2").text(), "Freunde 4");
    assert_eq!(head.texts("button"), ["Freund hinzufügen"]);
}

#[test]
fn a_request_and_sent_invitations_share_one_panel() {
    let page = open("/friends");
    let panel = page.one(".requests");
    assert_eq!(panel.one("h2").text(), "Offene Anfrage 1");
    assert_eq!(panel.texts(".reply button"), ["Annehmen", "Ablehnen"]);
    assert!(
        panel
            .one("details summary")
            .text()
            .starts_with("Gesendete Einladungen")
    );
    assert!(page.place(".requests") < page.place(".contacts"));
}

#[test]
fn people_are_shown_with_their_initial() {
    let page = open("/friends");
    assert_eq!(page.texts(".contacts .face"), ["A", "J", "L", "T"]);
}

// 06 Sharing

#[test]
fn sharing_starts_with_its_two_actions_and_open_requests_first() {
    let page = open("/sharing");
    assert_eq!(page.texts(".share-actions button"), ["Teilen", "Anfragen"]);
    let pending = page.one(".pending");
    assert_eq!(pending.one("h2").text(), "Ausstehend 2");
    assert!(page.place(".share-actions") < page.place(".pending"));
    assert!(page.place(".pending") < page.place(".pair"));
}

// 07 Compare

#[test]
fn compare_switches_between_alone_and_with_others_below_the_heading() {
    let page = open("/compare");
    assert_eq!(page.texts(".line-tabs button"), ["Alleine", "Mit anderen"]);
    assert!(page.place(".page-head") < page.place(".line-tabs"));
    assert!(page.all(".page-head .line-tabs").is_empty());
}

// 08 Song League

#[test]
fn league_reads_week_recommendations_standings_then_other_leagues() {
    let page = open("/league");
    let order = [
        page.place(".week-head"),
        page.place(".recommendations"),
        page.place(".standings"),
        page.place(".more-leagues"),
    ];
    assert!(order.is_sorted(), "{order:?}");
    assert_eq!(
        page.one(".week-head h2").text(),
        "Freitagsrunde · Diese Woche"
    );
    assert!(
        page.one(".week-head")
            .text()
            .contains("Neue Runde Fr, 00:00")
    );
}

#[test]
fn podium_puts_the_winner_in_the_middle_with_a_step_each() {
    let page = open("/league");
    let steps = page.all(".podium li");
    let classes: Vec<_> = steps.iter().map(|s| s.get("class")).collect();
    assert_eq!(classes, ["place-1", "place-2", "place-3"]);
    assert!(steps.iter().all(|s| s.all(".step").len() == 1));
    assert_eq!(
        page.one(".standings .panel-head button").text(),
        "Alle Plätze"
    );
}

#[test]
fn an_invitation_waits_with_the_other_leagues() {
    let page = open("/league");
    let more = page.one(".more-leagues");
    assert_eq!(more.one("h2").text(), "Weitere Ligen");
    assert!(more.one(".invitation summary").text().contains("Bürofunk"));
    assert_eq!(more.all(".invitation summary .badge").len(), 1);
}

// 09 and 12 Settings

#[test]
fn settings_tiles_carry_the_short_names_of_the_sketch() {
    let page = open("/settings");
    assert_eq!(
        page.texts(".setting-groups h2"),
        [
            "Auf diesem Gerät",
            "Konto & Dienste",
            "Information & Verwaltung"
        ]
    );
    assert_eq!(
        page.texts(".setting-tile strong"),
        [
            "Darstellung",
            "Navigation",
            "Barrierefreiheit",
            "Konto & Verbindungen",
            "Sync & Erfassung",
            "Benachrichtigungen",
            "Datenschutz & Daten",
            "Rechtliches",
            "Admin-Einstellungen"
        ]
    );
    // The symbol of the category and the arrow.
    assert!(
        page.all(".setting-tile")
            .iter()
            .all(|t| t.all("svg").len() == 2)
    );
}

#[test]
fn compact_settings_are_rows_in_the_same_order() {
    let normal = open("/settings");
    let compact = open_with("/settings", compact);
    assert_eq!(compact.all(".setting-tiles.rows").len(), 3);
    assert_eq!(
        compact.texts(".setting-tile strong"),
        normal.texts(".setting-tile strong")
    );
    assert!(normal.all(".setting-tiles.rows").is_empty());
}

// 10, 13 and 17 Legal

#[test]
fn legal_topics_use_the_same_tiles_with_and_without_signing_in() {
    for page in [
        open_signed_out("/legal"),
        open("/legal"),
        open("/settings/legal"),
    ] {
        assert_eq!(
            page.texts(".setting-groups h2"),
            ["Daten & Rechte", "Über Analytify"]
        );
        assert_eq!(page.all(".setting-tile").len(), 7);
        assert!(page.all(".questions").is_empty());
    }
}

#[test]
fn a_legal_topic_opens_in_the_list_with_its_neighbours() {
    for path in ["/legal?topic=spotify", "/settings/legal?topic=spotify"] {
        let page = open(path);
        let questions = page.all(".questions details");
        assert_eq!(questions.len(), 4, "{path}");
        let opened: Vec<_> = questions
            .iter()
            .filter(|q| q.get("open") == "true")
            .map(|q| q.one("summary").text())
            .collect();
        assert_eq!(opened, ["Was erfährt Spotify?"], "{path}");
    }
}

#[test]
fn an_unknown_legal_topic_shows_the_overview() {
    let page = open("/legal?topic=nothing");
    assert_eq!(page.all(".setting-tile").len(), 7);
}

/// The text of the link to an address.
fn link(page: &page::Node, address: &str) -> String {
    let links = page.all("a");
    let found = links.iter().find(|link| link.get("href") == address);
    found.map(|link| link.text()).unwrap_or_default()
}

/// The apps carry the list with them, the website has it as a file of its own.
#[test]
fn the_libraries_and_their_licences_are_one_tap_from_legal() {
    for page in [open_signed_out("/legal"), open("/settings/legal")] {
        assert_eq!(link(&page, "/legal/licences"), "Verwendete Bibliotheken");
    }
    let page = open_signed_out("/legal/licences");
    assert_eq!(page.one("h1").text(), "Verwendete Bibliotheken");
    assert_eq!(link(&page, "/licences.txt"), "Liste öffnen");
    let saved = include_str!("../../public/licences.txt");
    assert!(saved.contains("Permission is hereby granted"));
}

// Around the page

/// The library otherwise waits for the next picture and only then changes the page, which delays every
/// click by a picture.
#[test]
fn an_installed_app_changes_the_page_at_once() {
    for on_android in [false, true] {
        let page = crate::installed::page(&Preferences::default(), on_android);
        // The library makes its part of the page after this and before everything is loaded.
        let switch = r#"addEventListener("load", () => (window.interpreter.headless = true));"#;
        assert_eq!(page.matches(switch).count(), 1);
    }
    assert!(!include_str!("../../index.html").contains("interpreter"));
}

#[test]
fn installed_apps_play_the_strike_to_its_end() {
    let page = crate::installed::page(&Preferences::default(), false);
    assert!(page.contains("<html lang=\"en\" class=\"installed\">"));
    assert!(!page.contains("{app_title}"));
    assert!(!include_str!("../../index.html").contains("class=\"installed\""));
}

/// The first message of the page draws the app. If it gets lost, only another one can help, and that
/// one must not need the app itself.
#[test]
fn the_android_page_wakes_the_app_before_anything_is_drawn() {
    let page = crate::installed::page(&Preferences::default(), true);
    let (head, body) = page.split_once("<body>").unwrap();
    assert!(head.contains("setInterval"));
    assert!(head.contains(r#"window.ipc.postMessage('{"method":"user_event","params":null}')"#));
    assert!(!body.contains("setInterval"));
    // Only the window library for Android loses messages.
    let page = crate::installed::page(&Preferences::default(), false);
    assert!(!page.contains("setInterval"));
}

#[test]
fn installed_apps_start_in_the_chosen_colours() {
    use analytify_ui::{Background, Palette};
    let prefs = Preferences {
        palette: Palette::Iris,
        background: Background::Light,
        ..Default::default()
    };
    let page = crate::installed::page(&prefs, false);
    let look = analytify_ui::start_style(&prefs);
    // After the usual colours, so that it wins.
    assert!(page.find(&look).unwrap() > page.find("--start-page:#1c1c1c").unwrap());
    assert!(look.contains("#f4f4f2"));
    // The apps have no such file, and the page would wait for it.
    assert!(!page.contains("<script src"));
}

/// The way to the app and back is too long for this, so the page itself answers a finger.
#[test]
fn installed_apps_answer_a_touch_in_the_page() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("public/assets");
    let file = std::fs::read_dir(folder).unwrap().flatten().next().unwrap();
    let script = std::fs::read_to_string(file.path()).unwrap();
    assert!(script.contains("pointerdown"));
    for on_android in [true, false] {
        let page = crate::installed::page(&Preferences::default(), on_android);
        let (head, _) = page.split_once("<body>").unwrap();
        assert!(head.contains(&format!("<script>{script}</script>")));
    }
}

/// In the installed apps every element that reports its arrival stops the page for a question to the
/// app. One for each song and each menu froze the Android app for seconds.
#[test]
fn a_page_opens_without_a_question_for_every_entry_and_menu() {
    let stats = page::open("/stats");
    let entries = stats.all("button.entry").len();
    assert!(entries >= 20, "only {entries} entries");
    assert_eq!(stats.listeners("button.entry", "onclick"), entries);
    for path in ["/stats", "/history", "/playlists", "/friends", "/settings"] {
        // Only the name at the top asks for its place, once at the start.
        let asking = page::open(path).listeners("*", "onmounted");
        assert_eq!(asking, 1, "{path}");
    }
}

/// Browsers keep a file from `assets` for good, so other content needs another name.
#[test]
fn the_script_of_the_start_is_named_after_its_content() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("public/assets");
    let files: Vec<_> = std::fs::read_dir(folder).unwrap().flatten().collect();
    assert_eq!(files.len(), 1);
    let mut number: u32 = 0x811c_9dc5;
    for byte in std::fs::read(files[0].path()).unwrap() {
        number = (number ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    let name = format!("start-{number:08x}.js");
    assert_eq!(files[0].file_name().to_string_lossy(), name);
    let html = include_str!("../../index.html");
    assert!(html.contains(&format!("<script src=\"/assets/{name}\"></script>")));
}

/// The splash and the bars of the phone continue the page without a visible step.
#[test]
fn the_system_bars_have_the_colour_of_the_page() {
    use analytify_ui::{Background, Palette, Theme};
    let css = Theme::new(Palette::default(), Background::default()).css();
    let page = css
        .split("--page:")
        .nth(1)
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let html = include_str!("../../index.html");
    assert!(html.contains(&format!("name=\"theme-color\" content=\"{page}\"")));
    assert!(html.contains(&analytify_ui::start_style(&Preferences::default())));
    let android = include_str!("../../android/res/values/styles.xml");
    for bar in ["windowBackground", "statusBarColor", "navigationBarColor"] {
        assert!(
            android.contains(&format!("android:{bar}\">{page}<")),
            "{bar}"
        );
    }
    let installed = include_str!("../../public/app-manifest.json");
    for role in ["background_color", "theme_color"] {
        assert!(
            installed.contains(&format!("\"{role}\": \"{page}\"")),
            "{role}"
        );
    }
}

/// The dots lie behind every page and only their position belongs to it.
#[test]
fn dots_have_another_place_on_every_page() {
    let place = |path| {
        let page = open(path);
        assert_eq!(page.all(".dots").len(), 1, "{path}");
        page.one(".dots").get("style").to_string()
    };
    let login = open_signed_out("/").one(".dots").get("style").to_string();
    let more = ["/settings", "/playlists/night"];
    let mut places: Vec<_> = PAGES.into_iter().chain(more).map(place).collect();
    places.push(login);
    let count = places.len();
    places.sort();
    places.dedup();
    assert_eq!(places.len(), count, "{places:?}");
}

#[test]
fn dots_can_be_turned_off() {
    let page = open_with("/stats", |prefs| prefs.dots = false);
    assert_eq!(page.all(".dots").len(), 0);
}

#[test]
fn one_highlight_moves_between_the_tabs_of_each_bar() {
    let page = open("/stats");
    for bar in [".tabs.slider", ".bottom.slider", ".segmented.slider"] {
        assert_eq!(page.all(bar).len(), 1, "{bar}");
    }
}

// Website

#[test]
fn the_installed_website_has_the_icon_of_the_apps() {
    assert!(
        include_bytes!("../../public/icon-256.png") == include_bytes!("../../icons/256x256.png")
    );
    assert!(
        include_bytes!("../../public/icon-512.png") == include_bytes!("../../icons/512x512.png")
    );
}

/// Light and dark colours of the launcher icon, from the brand files. Android picks the folder.
#[test]
fn the_android_icon_follows_the_system_theme() {
    let light = include_str!("../../android/res/values/icon.xml");
    let dark = include_str!("../../android/res/values-night/icon.xml");
    let brand_light = include_str!("../../../../docs/assets/brand/mobile-light.svg");
    let brand_dark = include_str!("../../../../docs/assets/brand/mobile-dark.svg");
    for (colours, brand, background, symbol) in [
        (light, brand_light, "#FFFFFF", "#08783A"),
        (dark, brand_dark, "#151515", "#1ED760"),
    ] {
        for (name, colour) in [("icon_background", background), ("icon_symbol", symbol)] {
            assert!(brand.contains(&format!("fill=\"{colour}\"")), "{colour}");
            assert!(
                colours.contains(&format!("<color name=\"{name}\">{colour}</color>")),
                "{name} {colour}"
            );
        }
    }
    let icon = include_str!("../../android/res/mipmap-anydpi-v26/ic_launcher.xml");
    let symbol = include_str!("../../android/res/drawable/analytify_symbol.xml");
    assert!(icon.contains("<background android:drawable=\"@color/icon_background\""));
    assert!(icon.contains("<foreground android:drawable=\"@drawable/analytify_symbol\""));
    assert_eq!(symbol.matches("android:fillColor=").count(), 2);
    assert_eq!(
        symbol
            .matches("android:fillColor=\"@color/icon_symbol\"")
            .count(),
        2
    );
    // Themed icons take only the shape and colour it from the wallpaper.
    assert!(icon.contains("<monochrome android:drawable=\"@drawable/analytify_symbol\""));
}

/// The app always opens on a dark page. Android would otherwise show its own white one in light mode.
#[test]
fn the_android_start_keeps_the_bright_symbol() {
    let theme = include_str!("../../android/res/values/styles.xml");
    let page = "#1c1c1c";
    assert!(theme.contains(&format!("windowBackground\">{page}<")));
    let start_page = theme.split("windowSplashScreenBackground").nth(1).unwrap();
    assert!(start_page.split('<').next().unwrap().ends_with(page));
    assert!(theme.contains("windowSplashScreenAnimatedIcon"));
    assert!(theme.contains(">@drawable/start_symbol<"));
    let start = include_str!("../../android/res/drawable/start_symbol.xml");
    let icon = include_str!("../../android/res/drawable/analytify_symbol.xml");
    assert_eq!(
        start.replace("#1ED760", "@color/icon_symbol"),
        icon.replace("launcher icon", "start screen")
    );
}

/// Android restarts the window for every change that is not listed. The window library does not
/// survive that, and the network of the SIM card alone is enough, even right after the start.
#[test]
fn android_never_restarts_the_window() {
    let manifest = include_str!("../../android/AndroidManifest.xml");
    let handled = manifest.split("configChanges=\"").nth(1).unwrap();
    let handled: Vec<_> = handled.split('"').next().unwrap().split('|').collect();
    for change in [
        "mcc",
        "mnc",
        "locale",
        "layoutDirection",
        "touchscreen",
        "keyboard",
        "keyboardHidden",
        "navigation",
        "orientation",
        "screenLayout",
        "screenSize",
        "smallestScreenSize",
        "density",
        "uiMode",
        "colorMode",
        "fontScale",
        "fontWeightAdjustment",
        "grammaticalGender",
    ] {
        assert!(handled.contains(&change), "{change}");
    }
}

// Links to the settings

#[test]
fn an_app_without_settings_offers_no_way_there() {
    #[derive(Clone, PartialEq, Routable)]
    enum Only {
        #[route("/")]
        Way {},
    }
    #[component]
    fn Way() -> Element {
        rsx! {
            SettingsLink { to: "/settings/appearance", "Alle Ansichten" }
        }
    }
    fn with() -> Element {
        rsx! {
            Router::<Only> {}
        }
    }
    fn without() -> Element {
        use_context_provider(|| NoSettings);
        with()
    }
    assert_eq!(page::draw_part(with).texts("a"), ["Alle Ansichten"]);
    assert!(page::draw_part(without).all("a").is_empty());
}
