//! Choices on this device. Each one may only change what it says.

mod around;

use analytify_core::Capabilities;
use analytify_stage::{Node, Page, Shelf, Stage, everything};
use analytify_ui::{
    Background, CompareStart, Density, Feature, Glass, Language, Layout, Palette, PerRow,
    Preferences, TextSize, Width, use_ui,
};
use around::settings;
use dioxus::prelude::*;

fn appearance() -> Page {
    Stage::new(|| settings("appearance", ""), &Shelf::default()).open()
}

/// A group, the button to press there, and what that has to change.
type Step = (&'static str, &'static str, fn(&mut Preferences));

/// Presses one after the other, and each must change exactly this.
fn changes(page: &mut Page, steps: &[Step]) {
    let mut expected = page.prefs();
    for (group, button, change) in steps {
        press_in_group(page, group, button);
        change(&mut expected);
        assert_eq!(page.prefs(), expected, "{group}: {button}");
        assert_eq!(pressed(page, group), [*button], "{group}");
    }
}

/// The same word can stand in several groups, such as “Off”.
fn press_in_group(page: &mut Page, group: &str, button: &str) {
    let place = {
        let mut found = of_group(page, group).into_iter();
        let found = found.find(|b| b.text() == button);
        place_of(page, found.expect(button))
    };
    page.press_nth("button", place);
}

/// Which of all buttons on the page this one is.
fn place_of(page: &Page, button: &Node) -> usize {
    let all = page.all("button");
    let place = all.iter().position(|b| std::ptr::eq(*b, button));
    place.expect("a button of this page")
}

fn of_group<'a>(page: &'a Page, group: &str) -> Vec<&'a Node> {
    let all = page.all("*").into_iter();
    let found = all.filter(|n| n.get("role") == "group" && n.get("aria-label") == group);
    let found: Vec<_> = found.collect();
    assert_eq!(found.len(), 1, "{group}");
    found[0].all("button")
}

fn pressed(page: &Page, group: &str) -> Vec<String> {
    let buttons = of_group(page, group).into_iter();
    let buttons = buttons.filter(|b| b.get("aria-pressed") == "true");
    buttons.map(|b| b.text()).collect()
}

/// Presses the switch and returns whether it is on afterwards.
fn switch(page: &mut Page, label: &str) -> bool {
    let place = switches(page).iter().position(|(name, _)| name == label);
    page.press_nth("button.switch-row", place.expect(label));
    is_on(page, label)
}

fn switches(page: &Page) -> Vec<(String, bool)> {
    let all = page.all("button.switch-row").into_iter();
    all.map(|s| (s.one(".label").text(), s.get("aria-checked") == "true"))
        .collect()
}

fn is_on(page: &Page, label: &str) -> bool {
    let all = switches(page);
    all.iter().find(|(name, _)| name == label).expect(label).1
}

#[test]
fn every_choice_of_appearance_changes_only_itself() {
    let mut page = appearance();
    changes(
        &mut page,
        &[
            ("Palette", "Ocean", |p| p.palette = Palette::Ocean),
            ("Background", "Ash", |p| p.background = Background::Ash),
            ("Glass", "Off", |p| p.glass = Glass::Off),
            ("Default for all lists", "Compact", |p| {
                p.density = Density::Compact
            }),
            ("Comparison on opening", "One week earlier", |p| {
                p.compare_start = CompareStart::WeekEarlier
            }),
            ("Comparison on opening", "Off", |p| {
                p.compare_start = CompareStart::Off
            }),
        ],
    );
    let last = PerRow::ALL[2];
    press_in_group(
        &mut page,
        analytify_ui::per_row_label(Language::En),
        &last.name(),
    );
    assert_eq!(page.prefs().per_row, last);
    assert!(!switch(
        &mut page,
        analytify_ui::highlight_label(Language::En)
    ));
    assert!(!page.prefs().highlight_first);
}

#[test]
fn another_language_shows_at_once() {
    let mut page = appearance();
    page.press("Deutsch");
    assert_eq!(page.one("h1").text(), "Darstellung");
    page.press("English");
    assert_eq!(page.prefs().language, Some(Language::En));
    page.press("Same as device");
    assert_eq!(page.prefs().language, None);
}

#[test]
fn a_background_belongs_to_the_half_of_the_day_that_shows() {
    let mut page = appearance();
    // The device of these tests is dark.
    assert!(switch(&mut page, "Switch with the system"));
    assert!(
        page.text()
            .contains("one background each for light and dark")
    );
    let mut expected = page.prefs();
    press_in_group(&mut page, "Background", "Onyx");
    expected.night_background = Background::Onyx;
    assert_eq!(page.prefs(), expected);
    assert_eq!(pressed(&page, "Background"), ["Onyx"]);
    // Off again brings back what was chosen before.
    assert!(!switch(&mut page, "Switch with the system"));
    assert_eq!(pressed(&page, "Background"), ["Dark"]);
}

#[test]
fn on_a_light_device_the_choice_belongs_to_the_day() {
    fn light() -> Element {
        let mut ui = use_ui();
        use_hook(|| ui.system_dark.set(false));
        settings("appearance", "")
    }
    let stage = Stage::new(light, &Shelf::default());
    let mut page = stage.prefers(|p| p.follow_system = true).open();
    let mut expected = page.prefs();
    press_in_group(&mut page, "Background", "Ash");
    expected.day_background = Background::Ash;
    assert_eq!(page.prefs(), expected);
}

#[test]
fn a_view_for_one_feature_leaves_the_others_alone() {
    let stage = Stage::new(|| settings("appearance", ""), &Shelf::default());
    let full = Layout {
        width: Width::Full,
        ..Layout::default()
    };
    let mut page = stage
        .prefers(|p| p.layouts = [(Feature::Playlists, full)].into())
        .open();
    page.press("Playlists: Use default");
    assert_eq!(page.dialog(), "");
    page.press_in(".popover button", "Compact");
    let prefs = page.prefs();
    assert_eq!(
        prefs.layout(Feature::Playlists).density,
        Some(Density::Compact)
    );
    // The width was chosen on the page of the feature and stays.
    assert_eq!(prefs.layout(Feature::Playlists).width, full.width);
    assert_eq!(prefs.layouts.len(), 1);
    assert!(page.can_press("Playlists: Compact") && page.can_press("History: Use default"));
}

#[test]
fn a_source_that_can_less_offers_less() {
    let shelf = Shelf::default().that_can(Capabilities::default());
    let page = Stage::new(|| settings("appearance", ""), &shelf).open();
    let text = page.text();
    assert!(!text.contains("Comparison on opening") && !text.contains("compare with"));
    assert!(
        !page
            .texts(".order li")
            .iter()
            .any(|row| row.contains("Song League"))
    );
    assert!(!page.can_press("Playlists: Use default"));
}

#[test]
fn accessibility_changes_only_itself() {
    let mut page = Stage::new(|| settings("accessibility", ""), &Shelf::default()).open();
    changes(
        &mut page,
        &[
            ("Text size", "Large", |p| p.text_size = TextSize::Large),
            ("Text size", "Larger", |p| p.text_size = TextSize::Larger),
        ],
    );
    assert!(switch(&mut page, "Reduce motion") && page.prefs().less_motion);
    assert!(!switch(&mut page, "Dots in the background") && !page.prefs().dots);
    page.press("Change the glass effect");
    assert_eq!(page.address(), "/settings/appearance?topic=glass");
}

#[test]
fn a_link_can_open_one_part_of_appearance() {
    let page = Stage::new(|| settings("appearance", "glass"), &Shelf::default()).open();
    assert_eq!(page.one("h1").text(), "Glass");
    let all = page.all(".setting-list a").into_iter();
    let here: Vec<_> = all.filter(|a| a.get("aria-current") == "page").collect();
    assert_eq!(here.len(), 1);
    assert_eq!(here[0].text(), "Appearance");
    assert_eq!(page.texts("section h2"), ["Glass"]);
    // The word only means something under Appearance.
    let page = Stage::new(|| settings("accessibility", "glass"), &Shelf::default()).open();
    assert_eq!(page.one("h1").text(), "Accessibility");
    let page = Stage::new(|| settings("appearance", "elsewhere"), &Shelf::default()).open();
    assert_eq!(page.one("h1").text(), "Appearance");
}

fn navigation() -> Page {
    Stage::new(|| settings("navigation", ""), &Shelf::default()).open()
}

/// The names in both ordered lists and in the one under “More”.
fn bars(page: &Page) -> [Vec<String>; 3] {
    let names = |list: &Node| {
        let rows = list.all("li").into_iter();
        rows.map(|row| row.texts(".grow").concat())
            .collect::<Vec<_>>()
    };
    let ordered = page.all("ol.order");
    let more = page.all("ul.order");
    let more = more.first().map(|list| names(list)).unwrap_or_default();
    [names(ordered[0]), more, names(ordered[1])]
}

#[test]
fn the_bottom_bar_is_full_until_something_leaves_it() {
    let mut page = navigation();
    assert_eq!(page.one("h1").text(), "Navigation");
    assert_eq!(page.all("section").len(), 2);
    assert!(
        page.texts("section small")
            .contains(&"This device".to_string())
    );
    let [bar, more, _] = bars(&page);
    assert_eq!(bar, ["Stats", "History", "Playlists", "Friends"]);
    assert_eq!(more, ["Sharing", "Compare", "Song League"]);
    assert!(page.text().contains("The bar is full."));
    assert!(!page.can_press("Compare: Add"));
    page.press("History: remove from the bar");
    assert_eq!(bars(&page)[0], ["Stats", "Playlists", "Friends"]);
    assert!(!page.text().contains("The bar is full."));
    page.press("Compare: Add");
    assert_eq!(bars(&page)[0], ["Stats", "Playlists", "Friends", "Compare"]);
    assert!(bars(&page)[1].contains(&"History".to_string()));
}

#[test]
fn the_last_one_stays_in_the_bottom_bar() {
    let mut page = navigation();
    for name in ["Stats", "History", "Playlists"] {
        page.press(&format!("{name}: remove from the bar"));
    }
    assert_eq!(bars(&page)[0], ["Friends"]);
    assert!(!page.can_press("Friends: remove from the bar"));
}

/// Presses a button in one of the two lists. The first one is the bottom bar.
fn step(page: &mut Page, list: usize, name: &str) {
    let found = page.all("ol.order")[list].all("button").into_iter();
    let mut found = found.filter(|b| b.get("aria-label") == name);
    let place = place_of(page, found.next().expect(name));
    page.press_nth("button", place);
}

#[test]
fn both_bars_have_an_order_of_their_own() {
    let mut page = navigation();
    let tabs = bars(&page)[2].clone();
    step(&mut page, 0, "Stats: move down");
    assert_eq!(bars(&page)[0], ["History", "Stats", "Playlists", "Friends"]);
    assert_eq!(bars(&page)[2], tabs);
    let before = page.prefs().shortcuts;
    step(&mut page, 1, "Playlists: move up");
    assert_eq!(bars(&page)[2][..3], ["Stats", "Playlists", "History"]);
    assert_eq!(page.prefs().shortcuts, before);

    // Each list has its own way back.
    let restore = |page: &mut Page, which: usize| {
        let all = page.all("button");
        let all = all.iter().enumerate();
        let mut all = all.filter(|(_, b)| b.text() == "Restore defaults");
        let place = all.nth(which).unwrap().0;
        page.press_nth("button", place);
    };
    page.press("History: remove from the bar");
    restore(&mut page, 0);
    let fresh = Preferences::default();
    let prefs = page.prefs();
    assert_eq!(
        (prefs.shortcuts, prefs.outside_bar),
        (fresh.shortcuts, fresh.outside_bar)
    );
    assert_ne!(prefs.tabs, fresh.tabs);
    restore(&mut page, 1);
    assert_eq!(page.prefs().tabs, fresh.tabs);
}

#[test]
fn the_first_and_last_place_go_no_further() {
    let mut can = everything();
    can.online = false;
    let shelf = Shelf::default().that_can(can);
    let page = Stage::new(|| settings("navigation", ""), &shelf).open();
    for list in page.all("ol.order") {
        let rows = list.all("li");
        let off = |row: usize, step: usize| rows[row].all(".steps button")[step].get("disabled");
        assert_eq!((off(0, 0), off(0, 1)), ("true", "false"));
        let last = rows.len() - 1;
        assert_eq!((off(last, 0), off(last, 1)), ("false", "true"));
    }
}

#[test]
fn what_this_source_does_not_offer_keeps_its_place() {
    let mut can = everything();
    can.games = false;
    let stage = Stage::new(
        || settings("navigation", ""),
        &Shelf::default().that_can(can),
    );
    let (league, stats, history) = (Feature::League, Feature::Stats, Feature::History);
    let start = move |p: &mut Preferences| {
        p.shortcuts = vec![league, stats, history];
        p.tabs = vec![stats, league, history];
    };
    let mut page = stage.prefers(start).open();
    assert!(!page.text().contains("Song League"));
    step(&mut page, 0, "Stats: move down");
    assert_eq!(page.prefs().shortcuts[..3], [league, history, stats]);
    step(&mut page, 1, "Stats: move down");
    assert_eq!(page.prefs().tabs[..3], [history, league, stats]);
}

fn alerts() -> Page {
    Stage::new(|| settings("notifications", ""), &Shelf::default()).open()
}

#[test]
fn a_muted_feature_keeps_its_single_choices() {
    let mut page = alerts();
    // Nothing can send a push yet, so the page must not pretend it can.
    let push = page.all("button.switch-row")[0];
    assert_eq!(
        (push.get("disabled"), push.get("aria-checked")),
        ("true", "false")
    );
    assert_eq!(page.texts("section h2")[1], "Stats & History");
    assert!(!page.texts("section h2").contains(&"History".to_string()));

    assert!(!switch(&mut page, "Collection failed"));
    assert!(!page.prefs().event_on("stats.failed"));
    assert!(page.prefs().event_on("stats.reconnect"));
    // Stats and History share their alerts.
    page.press_nth("button.switch-row", 1);
    let prefs = page.prefs();
    assert_eq!(prefs.muted, [Feature::Stats, Feature::History]);
    let single = page.all(".nested .switch-row");
    assert_eq!(
        (single[0].get("disabled"), single[1].get("disabled")),
        ("true", "true")
    );
    // The other features go on.
    assert_eq!(single[2].get("disabled"), "false");
    page.press_nth("button.switch-row", 1);
    assert!(page.prefs().muted.is_empty());
    assert!(!is_on(&page, "Collection failed") && is_on(&page, "Spotify needs reconnecting"));
    assert!(switch(&mut page, "Collection failed"));
    assert_eq!(page.prefs(), Preferences::default());
}

#[test]
fn muting_another_feature_leaves_history_alone() {
    let mut page = alerts();
    let place = page
        .texts("section h2")
        .iter()
        .position(|h| h == "Playlists");
    let place = place_of(&page, page.all("section")[place.unwrap()].all("button")[0]);
    page.press_nth("button", place);
    assert_eq!(page.prefs().muted, [Feature::Playlists]);
}

#[test]
fn the_overview_follows_the_compact_view() {
    for density in [Density::Normal, Density::Compact] {
        let stage = Stage::new(|| settings("", ""), &Shelf::default());
        let page = stage.prefers(|p| p.density = density).open();
        let rows = page.all("div.setting-tiles.rows").len();
        let all = page.all("div.setting-tiles").len();
        assert_eq!((rows > 0, all), (density == Density::Compact, 3));
        assert!(rows == 0 || rows == all);
        // Three in a group stay low here, but not under Legal.
        assert_eq!(page.all("div.setting-tiles.low").len(), all);
        let legal = Stage::new(|| settings("legal", ""), &Shelf::default()).open();
        assert!(legal.all("div.setting-tiles.low").is_empty());
    }
}
