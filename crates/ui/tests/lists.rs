//! Pictures, lists, their controls, the calendar and the chart.

use analytify_core::{Art, Date, Movement};
use analytify_stage::{Key, Node, Page, Shelf, Stage, note};
use analytify_ui::{
    Calendar, ChartPoint, Check, Chip, Choice, Collection, Cover, Density, Dots, Feature, Flame,
    Icon, Layout, MovementBadge, OneOf, PerRow, RankChart, Row, SearchField, Segmented, ShowMore,
    Split, Steps, Switch, Symbol, WeekStrip, Width,
};
use dioxus::prelude::*;
use std::cell::Cell;

fn open(screen: fn() -> Element) -> Page {
    Stage::new(screen, &Shelf::default()).open()
}

fn all(page: &Node, selector: &str, name: &str) -> Vec<String> {
    let found = page.all(selector);
    found.iter().map(|n| n.get(name).to_string()).collect()
}

#[test]
fn a_cover_leads_to_spotify_only_with_a_verified_page() {
    fn screen() -> Element {
        let art = Art {
            image: Some("https://img.example/a".into()),
            seed: 1,
        };
        rsx! {
            Cover { art: art.clone(), name: "Neon", url: "https://music.example/neon" }
            Cover { art: art.clone(), name: "Mira", round: true }
            Cover { art: Art { image: None, seed: 1 }, name: "Favourites", heart: true }
            Cover { art, name: "Favourites", heart: true }
        }
    }
    let page = open(screen);
    let link = page.one("a.cover");
    assert_eq!(link.get("href"), "https://music.example/neon");
    assert_eq!(link.get("aria-label"), "Open Neon in Spotify");
    assert_eq!(
        all(&page, "span.cover", "class"),
        ["cover round", "cover", "cover"]
    );
    assert_eq!(all(&page, "span.cover", "aria-hidden"), ["true"; 3]);
    // A real picture is better than the heart.
    assert_eq!(all(&page, "img", "src"), ["https://img.example/a"; 3]);
    assert_eq!(page.all(".heart").len(), 1);
    let page = Stage::new(screen, &Shelf::default()).german().open();
    assert_eq!(
        page.one("a.cover").get("aria-label"),
        "Neon in Spotify öffnen"
    );
}

#[test]
fn a_picture_that_does_not_load_gives_way_until_there_is_another() {
    fn screen() -> Element {
        let mut number = use_signal(|| 1);
        let image = Some(format!("https://img.example/{number}"));
        rsx! {
            Cover { art: Art { image, seed: 1 }, name: "Neon" }
            button { onclick: move |_| number += 1, "Next" }
        }
    }
    let mut page = open(screen);
    page.picture_breaks("img");
    assert!(page.all("img").is_empty());
    assert_eq!(page.all(".cover svg").len(), 1);
    page.press("Next");
    assert_eq!(page.one("img").get("src"), "https://img.example/2");
}

thread_local! {
    static SEED: Cell<u32> = const { Cell::new(0) };
}

/// Every number of a drawing in one line.
fn drawing(seed: u32) -> String {
    fn screen() -> Element {
        rsx! {
            Cover { art: Art { image: None, seed: SEED.get() }, name: "Neon" }
        }
    }
    SEED.set(seed);
    let page = open(screen);
    let mut out = vec![page.all("svg rect")[0].get("fill").to_string()];
    out.push(page.one("g").get("transform").into());
    for shape in page.all("g *") {
        for name in [
            "d", "x", "y", "cx", "cy", "r", "width", "height", "fill", "stroke",
        ] {
            let value = shape.get(name);
            if !value.is_empty() {
                out.push(format!("{name}={value}"));
            }
        }
    }
    out.join(" ")
}

/// The numbers were worked out by hand from the rules of the drawing. A song keeps its picture, so
/// they never change.
#[test]
fn a_song_without_a_picture_always_gets_the_same_drawing() {
    let circles = "hsl(90 42% 26%) rotate(115 50 50) \
        cx=54 cy=62 r=29 fill=hsl(141 62% 62%) cx=54 cy=62 r=14 fill=hsl(90 45% 24%)";
    assert_eq!(drawing(1_732_050), circles);
    let bars = drawing(1_234_567);
    let (start, rest) = bars.split_at("hsl(127 42% 26%) rotate(326 50 50)".len());
    assert_eq!(start, "hsl(127 42% 26%) rotate(326 50 50)");
    let bar = |at: i32| {
        let (y, light) = (at * 22, 40 + at * 8);
        format!(" x=-30 y={y} width=160 height=10 fill=hsl(296 55% {light}%)")
    };
    assert_eq!(rest, (0..5).map(bar).collect::<String>());
    let hills = "hsl(174 42% 26%) rotate(333 50 50) \
        d=M-40 80 Q20 33 50 70 T140 50 V160 H-40z fill=hsl(257 55% 48%) \
        d=M-40 100 Q20 63 60 88 T140 80 V160 H-40z fill=hsl(257 60% 66%)";
    assert_eq!(drawing(987_654), hills);
    let squares = "hsl(193 42% 26%) rotate(27 50 50) \
        x=20 y=20 width=60 height=60 fill=hsl(17 60% 60%) \
        x=38 y=38 width=60 height=60 fill=hsl(193 50% 40%)";
    assert_eq!(drawing(1_618_033), squares);
    let rings = drawing(3_141_592);
    let (start, rest) = rings.split_at("hsl(232 42% 26%) rotate(238 50 50)".len());
    assert_eq!(start, "hsl(232 42% 26%) rotate(238 50 50)");
    let ring = |at: i32| {
        format!(
            " cx=50 cy=50 r={} fill=none stroke=hsl(298 65% 66%)",
            at * 12
        )
    };
    assert_eq!(rest, (1..5).map(ring).collect::<String>());
}

fn search() -> Element {
    let mut text = use_signal(|| "first".to_string());
    rsx! {
        SearchField {
            label: "Search songs",
            value: text(),
            oninput: move |new: String| {
                note(new.clone());
                text.set(new);
            },
            Chip { text: "2024", remove: "Remove", onremove: |()| note("removed") }
        }
        button { onclick: move |_| text.set("outside".into()), "Change" }
        button { onclick: move |_| text.set("second".into()), "Restore" }
    }
}

#[test]
fn a_search_is_only_replaced_from_outside() {
    let mut page = open(search);
    let field = |page: &Page| {
        let field = page.field("Search songs");
        (field.get("initial_value").to_string(), field.number())
    };
    let (value, first) = field(&page);
    assert_eq!(value, "first");
    page.fill("Search songs", "second");
    // Writing the text back would swallow what someone types meanwhile.
    assert_eq!(field(&page).1, first);
    page.press("Change");
    let (value, changed) = field(&page);
    assert_eq!(value, "outside");
    assert_ne!(changed, first);
    // Also if it was typed before.
    page.press("Restore");
    let (value, restored) = field(&page);
    assert_eq!(value, "second");
    assert_ne!(restored, changed);
    let changed = restored;
    assert_eq!(page.texts(".search .chip"), ["2024"]);
    page.press("Clear search");
    let (value, cleared) = field(&page);
    assert_eq!(value, "");
    assert_ne!(cleared, changed);
    assert!(!page.can_press("Clear search"));
    page.press("Remove: 2024");
    assert_eq!(page.notes(), ["second", "", "removed"]);
}

fn collections() -> Element {
    rsx! {
        Collection { feature: Feature::Stats, class: "songs", li { "One" } }
        Collection { feature: Feature::Stats, rows: true }
    }
}

#[test]
fn a_list_follows_the_view_of_its_page() {
    let looks = |layout: Layout| {
        let page = Stage::new(collections, &Shelf::default())
            .prefers(|prefs| {
                prefs.layouts.insert(Feature::Stats, layout);
            })
            .open();
        let class = all(&page, "ul", "class")
            .join(" | ")
            .replace("collection", "");
        let class = class.split_whitespace().collect::<Vec<_>>().join(" ");
        (class, all(&page, "ul", "style").join("|"))
    };
    let usual = Layout::default();
    let look = |class: &str, style: &str| (class.to_string(), style.to_string());
    assert_eq!(looks(usual), look("songs tiles | rows", "|"));
    let compact = Some(Density::Compact);
    let per_row = Some(PerRow::Three);
    assert_eq!(
        looks(Layout {
            density: compact,
            per_row,
            ..usual
        }),
        look("songs rows | rows", "|")
    );
    let wide = Layout {
        width: Width::TwoColumns,
        ..usual
    };
    assert_eq!(looks(wide), look("songs tiles columns | rows columns", "|"));
    let two = Layout {
        per_row: Some(PerRow::Two),
        ..usual
    };
    assert_eq!(
        looks(two),
        look("songs tiles per-row | rows", "--per-row:2|")
    );
    assert_eq!(
        looks(Layout { per_row, ..usual }),
        look("songs tiles per-row small-cards | rows", "--per-row:3|")
    );
}

fn split() -> Element {
    let mut open = use_signal(|| None::<&str>);
    rsx! {
        Split {
            open: open().is_some(),
            title: "About {open().unwrap_or_default()}",
            onclose: move |()| {
                note("closed");
                open.set(None);
            },
            list: rsx! {
                for name in ["One", "Two"] {
                    Row {
                        active: open() == Some(name),
                        any_open: open().is_some(),
                        onclick: move |()| open.set(Some(name)),
                        "{name}"
                    }
                }
            },
            details: rsx! {
                p { "Details" }
            },
        }
    }
}

#[test]
fn details_close_in_three_ways_and_give_the_focus_back() {
    let mut page = open(split);
    page.press_key(".split", Key::Escape);
    assert!(page.notes().is_empty());
    assert!(page.all("aside").is_empty() && page.all(".split.open").is_empty());
    assert_eq!(page.listeners(".entry", "onmounted"), 0);
    let leave: [fn(&mut Page); 3] = [
        |page| page.press("Close details"),
        |page| page.press_key(".split", Key::Escape),
        |page| page.press_nth(".backdrop", 0),
    ];
    for (leave, name) in leave.into_iter().zip(["One", "Two", "One"]) {
        page.press(name);
        assert_eq!(page.one("aside").get("aria-label"), format!("About {name}"));
        assert_eq!(page.texts("aside p"), ["Details"]);
        assert_eq!(page.all(".split.open").len(), 1);
        let open: Vec<_> = page.all(".entry");
        let open: Vec<_> = open
            .iter()
            .filter(|e| e.get("aria-expanded") == "true")
            .collect();
        assert_eq!((open.len(), open[0].text()), (1, name.to_string()));
        page.press_key(".split", Key::Enter);
        assert!(page.notes().is_empty());
        leave(&mut page);
        assert_eq!(page.notes(), ["closed"]);
        assert!(page.all("aside").is_empty());
        assert_eq!(page.focused(), name);
    }
    // Other details in place of the first ones leave the focus with the entry that was pressed.
    page.press("One");
    page.press("Two");
    page.press("Close details");
    assert_eq!(page.focused(), "Two");
}

#[test]
fn a_long_list_grows_when_its_end_comes_into_view() {
    fn screen() -> Element {
        rsx! {
            ShowMore { shown: 50, total: 1200, onmore: |()| note("more") }
            ShowMore { shown: 3, total: 3, onmore: |()| note("never") }
        }
    }
    let mut page = open(screen);
    assert_eq!(page.texts(".show-more small"), ["50 of 1,200"]);
    page.leaves_the_view(".show-more");
    assert!(page.notes().is_empty());
    page.comes_into_view(".show-more");
    page.press("Show more");
    assert_eq!(page.notes(), ["more", "more"]);
    let page = Stage::new(screen, &Shelf::default()).german().open();
    assert_eq!(page.texts(".show-more small"), ["50 von 1.200"]);
}

#[test]
fn a_movement_has_a_sign_and_says_it_in_words() {
    fn screen() -> Element {
        rsx! {
            MovementBadge { movement: Movement::Up { from: 9, by: 1 } }
            MovementBadge { movement: Movement::Down { from: 2, by: 3 } }
            MovementBadge { movement: Movement::Same }
            MovementBadge { movement: Movement::New }
            MovementBadge { movement: Movement::Unknown }
            Flame {}
        }
    }
    let page = open(screen);
    let classes = all(&page, ".movement", "class");
    let expected = ["up", "down", "same", "new", "same"];
    assert_eq!(classes, expected.map(|c| format!("movement {c}")));
    assert_eq!(page.texts(".movement span").len(), 10);
    let texts = [
        "Up 1 place, from #9",
        "Down 3 places, from #2",
        "Unchanged",
        "New, missing from the earlier list",
        "Not in the earlier list, which may be incomplete",
    ];
    assert_eq!(page.texts(".movement .sr"), texts);
    assert_eq!(all(&page, ".movement", "title"), texts);
    let signs = ["↑ 1", "↓ 3", "–", "● New", "?"];
    let shown = page.texts(".movement");
    for ((shown, sign), text) in shown.iter().zip(signs).zip(texts) {
        assert_eq!(*shown, format!("{sign} {text}"));
    }
    assert_eq!(page.one(".flame").get("title"), "One of the biggest climbs");
    let page = Stage::new(screen, &Shelf::default()).german().open();
    let texts = page.texts(".movement .sr");
    assert_eq!(texts[0], "1 Platz hoch, vorher #9");
    assert_eq!(texts[1], "3 Plätze runter, vorher #2");
}

fn controls() -> Element {
    let mut at = use_signal(|| 1);
    let mut on = use_signal(|| false);
    rsx! {
        Segmented {
            label: "Period",
            options: vec![(0, "Weeks".to_string()), (1, "Months".to_string()), (2, "Year".to_string())],
            value: at(),
            onchange: move |new| at.set(new),
        }
        Segmented { label: "Page", options: vec![(0, "Tab".to_string())], value: 0, wide: true, line: true, onchange: |_| () }
        Switch { label: "Sync", hint: "Both ways", checked: on(), onchange: move |new| on.set(new) }
        Switch { label: "Locked", checked: true, disabled: true, onchange: |_| note("never") }
        Check { checked: on(), onclick: |()| note("check"), "Newest" }
        Choice { chosen: on(), onclick: |()| note("choice"), "Oldest" }
        OneOf { group: "people", checked: on(), onclick: |()| note("person"), "Mira" }
        Steps { name: "Stats", up: "up", down: "down", first: true, last: false, onmove: |down| note(format!("first {down}")) }
        Steps { name: "League", up: "up", down: "down", first: false, last: true, onmove: |down| note(format!("last {down}")) }
    }
}

#[test]
fn a_row_of_choices_moves_towards_the_new_one() {
    let mut page = open(controls);
    let way = |page: &Page| all(page, ".segmented", "class").concat();
    assert_eq!(way(&page).trim(), "segmented slider");
    assert_eq!(
        all(&page, ".segmented button", "aria-pressed"),
        ["false", "true", "false"]
    );
    page.press("Year");
    assert_eq!(
        all(&page, ".segmented button", "aria-pressed"),
        ["false", "false", "true"]
    );
    assert_eq!(way(&page).trim(), "segmented slider ahead");
    page.press("Weeks");
    assert_eq!(way(&page).trim(), "segmented slider back again");
    assert_eq!(
        all(&page, ".line-tabs", "class")[0]
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["line-tabs", "slider", "wide"]
    );
    assert_eq!(all(&page, ".slider", "aria-label"), ["Period", "Page"]);
}

#[test]
fn controls_show_their_state_and_report_a_press() {
    let mut page = open(controls);
    let state = |page: &Page| {
        [
            page.all(".switch-row")[0].get("aria-checked").to_string(),
            page.one("button.check-row").get("aria-pressed").to_string(),
            page.one(".choice-row").get("aria-pressed").to_string(),
            page.one(".one-of input").get("checked").to_string(),
        ]
    };
    let ticks = |page: &Page| page.all(".check-row svg").len() + page.all(".choice-row svg").len();
    assert_eq!(
        (state(&page), ticks(&page)),
        (["false"; 4].map(String::from), 0)
    );
    page.press("Sync Both ways");
    assert_eq!(
        (state(&page), ticks(&page)),
        (["true"; 4].map(String::from), 3)
    );
    page.press("Sync Both ways");
    assert_eq!(state(&page)[0], "false");
    assert!(!page.can_press("Locked"));
    assert_eq!(page.texts(".switch-row small"), ["Both ways"]);
    page.press("Newest");
    page.press("Oldest");
    page.choose("Mira");
    assert_eq!(page.one(".one-of input").get("name"), "people");
    assert_eq!(page.notes(), ["check", "choice", "person"]);
    assert!(!page.can_press("Stats: up") && !page.can_press("League: down"));
    page.press("Stats: down");
    page.press("League: up");
    assert_eq!(page.notes(), ["first true", "last false"]);
}

#[test]
fn every_icon_has_its_own_drawing() {
    fn screen() -> Element {
        rsx! {
            for icon in [Icon::Star, Icon::StarFilled, Icon::Flame, Icon::More, Icon::Heart] {
                Symbol { icon }
            }
        }
    }
    let page = open(screen);
    assert_eq!(
        all(&page, "svg", "fill"),
        ["none", "currentColor", "currentColor", "none", "none"]
    );
    assert_eq!(
        all(&page, "svg", "stroke-width"),
        ["1.8", "1.8", "1.8", "3", "1.8"]
    );
    assert_eq!(all(&page, "svg", "aria-hidden"), ["true"; 5]);
    let paths = all(&page, "path", "d");
    // Both stars are the same, one of them is filled.
    assert_eq!(paths[0], paths[1]);
    assert_eq!(
        paths.iter().collect::<std::collections::HashSet<_>>().len(),
        4
    );
    assert!(
        paths
            .iter()
            .all(|path| path.starts_with('M') && path.len() > 5)
    );
}

fn day(day: u32) -> Date {
    Date::new(2026, 5, day)
}

#[test]
fn the_chart_has_the_first_place_on_top_and_a_gap_for_missing_days() {
    fn screen() -> Element {
        let ranks = [Some(1), Some(5), None, Some(10), Some(4)];
        let points = ranks.iter().enumerate().map(|(at, rank)| ChartPoint {
            date: day(1 + 2 * at as u32),
            rank: *rank,
        });
        rsx! {
            RankChart { points: points.collect::<Vec<_>>(), marked: vec![day(9)] }
        }
    }
    let page = open(screen);
    let lines = all(&page, "polyline", "points");
    // 582 wide and 194 high, with ten places and nine days.
    assert_eq!(lines, ["44.0,16.0 189.5,102.2", "480.5,210.0 626.0,80.7"]);
    let near = |name: &str, at: usize, expected: f64| {
        let value: f64 = all(&page, "circle", name)[at].parse().unwrap();
        assert!((value - expected).abs() < 0.1, "{name} {at}: {value}");
    };
    near("cx", 0, 44.0);
    near("cy", 0, 16.0);
    near("cx", 1, 189.5);
    near("cy", 2, 210.0);
    near("cx", 3, 626.0);
    assert_eq!(
        all(&page, "circle", "class"),
        ["dot", "dot", "dot", "dot marked"]
    );
    assert_eq!(all(&page, "circle", "r"), ["3.5", "3.5", "3.5", "7"]);
    assert_eq!(
        page.texts("circle title"),
        [
            "1 May 2026: #1",
            "3 May 2026: #5",
            "7 May 2026: #10",
            "9 May 2026: #4"
        ]
    );
    assert_eq!(page.texts("text"), ["#1", "#5", "#10", "1 May", "9 May"]);
    let grid: Vec<f64> = all(&page, "line", "y1")
        .iter()
        .map(|y| y.parse().unwrap())
        .collect();
    assert_eq!(all(&page, "line", "y1"), all(&page, "line", "y2"));
    assert_eq!(all(&page, "line", "x1"), ["44"; 3]);
    assert_eq!(all(&page, "line", "x2"), ["626"; 3]);
    assert!(grid[0] == 16.0 && (grid[1] - 102.2).abs() < 0.1 && grid[2] == 210.0);
    assert_eq!(all(&page, "text", "x"), ["36", "36", "36", "44", "626"]);
    let heights = all(&page, "text", "y");
    assert_eq!((heights[0].as_str(), heights[2].as_str()), ("21", "215"));
    assert_eq!(heights[3..], ["234", "234"]);
    assert_eq!(page.one("svg").get("viewBox"), "0 0 640 240");
}

#[test]
fn a_chart_of_one_day_or_none_does_not_break() {
    fn one() -> Element {
        rsx! {
            RankChart { points: vec![ChartPoint { date: day(1), rank: Some(3) }], marked: vec![] }
        }
    }
    let page = open(one);
    assert_eq!(all(&page, "circle", "cx"), ["335"]);
    assert_eq!(page.texts("text"), ["#1", "#3", "#5", "1 May"]);
    assert!(page.all("polyline").is_empty());

    fn never() -> Element {
        rsx! {
            RankChart {
                points: vec![ChartPoint { date: day(1), rank: None }, ChartPoint { date: day(2), rank: None }],
                marked: vec![],
            }
        }
    }
    let page = open(never);
    assert!(page.all("circle").is_empty() && page.all("polyline").is_empty());

    fn empty() -> Element {
        rsx! {
            RankChart { points: vec![], marked: vec![] }
        }
    }
    assert!(open(empty).all("svg").is_empty());
}

fn saved() -> Vec<Date> {
    vec![
        Date::new(2026, 3, 31),
        Date::new(2026, 4, 30),
        day(14),
        day(31),
    ]
}

#[test]
fn a_calendar_only_offers_days_with_data() {
    fn screen() -> Element {
        rsx! {
            Calendar { available: saved(), selected: day(14), onselect: |day: Date| note(day.to_string()) }
        }
    }
    let mut page = open(screen);
    let month = |page: &Page| page.one(".calendar-head strong").text();
    assert_eq!(month(&page), "May 2026");
    // The first of May was a Friday.
    let days = page.all(".calendar-grid button");
    assert_eq!(days.len(), 31);
    assert_eq!(days[0].get("style"), "grid-column-start:5");
    assert_eq!(days[1].get("style"), "");
    assert_eq!(
        page.texts(".weekday"),
        ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
    );
    let on = |page: &Page| {
        let days = page.all(".calendar-grid button");
        let on = days.iter().filter(|d| d.get("disabled") != "true");
        on.map(|d| d.get("aria-label").to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(on(&page), ["14 May 2026", "31 May 2026"]);
    let chosen: Vec<_> = all(&page, ".calendar-grid button", "aria-pressed");
    assert_eq!(chosen.iter().position(|p| p == "true"), Some(13));
    assert_eq!(chosen.iter().filter(|p| *p == "true").count(), 1);
    page.press("31 May 2026");
    assert_eq!(page.notes(), ["2026-05-31"]);
    assert!(!page.can_press("Next month"));
    page.press("Previous month");
    assert_eq!(
        (month(&page), on(&page)),
        ("April 2026".into(), vec!["30 April 2026".into()])
    );
    page.press("Previous month");
    assert_eq!(on(&page), ["31 March 2026"]);
    assert!(!page.can_press("Previous month"));
    page.press("Next month");
    assert_eq!(month(&page), "April 2026");
}

#[test]
fn a_calendar_starts_where_the_data_ends() {
    fn latest() -> Element {
        rsx! {
            Calendar { available: saved(), selected: None, onselect: |_| () }
        }
    }
    let page = open(latest);
    assert_eq!(page.one(".calendar-head strong").text(), "May 2026");
    assert!(!all(&page, ".calendar-grid button", "aria-pressed").contains(&"true".into()));
    // Data on the first day of a month belongs to that month and to no earlier one.
    fn edge() -> Element {
        rsx! {
            Calendar { available: vec![day(1), Date::new(2026, 6, 1)], selected: day(1), onselect: |_| () }
        }
    }
    let page = open(edge);
    assert!(!page.can_press("Previous month") && page.can_press("Next month"));
    fn empty() -> Element {
        rsx! {
            Calendar { available: vec![], selected: None, onselect: |_| () }
        }
    }
    assert_eq!(open(empty).texts("p"), ["No days saved yet."]);
}

fn week() -> Element {
    let mut chosen = use_signal(|| None::<Date>);
    rsx! {
        WeekStrip {
            available: vec![day(3), day(10), day(11), day(14), day(18)],
            selected: chosen(),
            title: "Choose a day",
            onselect: move |day: Option<Date>| {
                note(day.map_or("none".into(), |day| day.to_string()));
                chosen.set(day);
            },
            p { class: "why", "Only saved days" }
        }
    }
}

#[test]
fn a_week_moves_with_the_chosen_day() {
    let mut page = open(week);
    let days = |page: &Page| page.texts(".week-day").join(" ");
    assert_eq!(days(&page), "Mo 18 Tu 19 We 20 Th 21 Fr 22 Sa 23 Su 24");
    assert!(!page.can_press("Next week"));
    page.press("Previous week");
    assert_eq!(days(&page), "Mo 11 Tu 12 We 13 Th 14 Fr 15 Sa 16 Su 17");
    // The Sunday before is the last day with data in the earlier direction.
    page.press("Previous week");
    page.press("Previous week");
    assert!(!page.can_press("Previous week"));
    assert_eq!(days(&page), "Mo 27 Tu 28 We 29 Th 30 Fr 1 Sa 2 Su 3");
    // Most of a week decides its month.
    assert_eq!(page.one(".middle button").text(), "April");
    page.press("Next week");
    assert!(!page.can_press("4 May 2026"));
    page.press("10 May 2026");
    page.press("10 May 2026");
    assert_eq!(page.notes(), ["2026-05-10", "none"]);
    assert_eq!(days(&page), "Mo 4 Tu 5 We 6 Th 7 Fr 8 Sa 9 Su 10");

    page.press("May");
    assert_eq!(page.texts(".popover .why"), ["Only saved days"]);
    page.press_in(".calendar-grid button", "14 May 2026");
    assert_eq!(page.notes(), ["2026-05-14"]);
    assert!(page.all(".popover").is_empty());
    assert_eq!(days(&page), "Mo 11 Tu 12 We 13 Th 14 Fr 15 Sa 16 Su 17");
    let pressed = all(&page, ".week-day", "aria-pressed");
    assert_eq!(pressed.iter().position(|p| p == "true"), Some(3));
}

#[test]
fn a_week_that_starts_with_the_first_day_has_none_before_it() {
    fn screen() -> Element {
        rsx! {
            WeekStrip {
                available: vec![day(11), day(18)],
                selected: day(11),
                title: "",
                onselect: |_| (),
            }
        }
    }
    let mut page = open(screen);
    assert!(!page.can_press("Previous week"));
    page.press("Next week");
    assert!(page.can_press("Previous week") && !page.can_press("Next week"));
}

#[test]
fn without_a_day_there_is_no_week() {
    fn screen() -> Element {
        rsx! {
            WeekStrip { available: vec![], selected: None, title: "", onselect: |_| () }
        }
    }
    assert!(open(screen).all(".week-strip").is_empty());
}

#[test]
fn the_dots_move_with_the_pages() {
    fn screen() -> Element {
        let mut at = use_signal(|| (0, 0));
        rsx! {
            Dots { across: at().0, deep: at().1 }
            button { onclick: move |_| at.set((3, 0)), "Across" }
            button { onclick: move |_| at.set((3, 1)), "Deeper" }
            button { onclick: move |_| at.set((99, 9)), "Too far" }
            button { onclick: move |_| at.set((0, 0)), "Start" }
        }
    }
    let mut page = open(screen);
    let look = |page: &Page| {
        let dots = page.one(".dots");
        let class = dots.get("class").trim_start_matches("dots").trim();
        (class.to_string(), dots.get("style").to_string())
    };
    let expected = |class: &str, style: &str| (class.to_string(), style.to_string());
    assert_eq!(look(&page), expected("", "--across:0;--deep:0"));
    page.press("Across");
    assert_eq!(look(&page), expected("ahead", "--across:3;--deep:0"));
    page.press("Deeper");
    assert_eq!(look(&page), expected("ahead again", "--across:3;--deep:1"));
    // Nothing lies beyond the last place.
    page.press("Too far");
    assert_eq!(look(&page), expected("ahead", "--across:8;--deep:1"));
    page.press("Start");
    assert_eq!(look(&page), expected("back again", "--across:0;--deep:0"));
}

#[test]
fn every_dot_lies_inside_its_layer_and_the_large_ones_have_a_trail() {
    fn screen() -> Element {
        rsx! {
            Dots { across: 0, deep: 0 }
        }
    }
    let page = open(screen);
    let widths = [
        ("far", 340),
        ("middle", 540),
        ("near", 780),
        ("trails", 780),
    ];
    for (layer, width) in widths {
        let style = page.one(&format!(".{layer}")).get("style");
        let found = style
            .split(';')
            .find_map(|part| part.strip_prefix("width:"));
        let found: f32 = found.unwrap().trim_end_matches('%').parse().unwrap();
        assert_eq!(found.round() as i32, width, "{layer}");
        assert!(
            style.contains(";--stop-0:") && style.contains(";--stop-4:"),
            "{style}"
        );
        let dots = all(&page, &format!(".{layer} i"), "style");
        let share = |dot: &str, name: &str| -> f32 {
            let part = dot.split(';').find_map(|part| part.strip_prefix(name));
            part.unwrap().trim_end_matches('%').parse().unwrap()
        };
        let far: Vec<_> = dots.iter().map(|dot| share(dot, "left:")).collect();
        let down: Vec<_> = dots.iter().map(|dot| share(dot, "top:")).collect();
        let inside = |all: &[f32]| all.iter().all(|at| (0.0..=108.0).contains(at));
        assert!(inside(&far) && inside(&down), "{layer}");
        // They reach from one end to the other.
        assert!(far.iter().any(|at| *at < 10.0) && far.iter().any(|at| *at > 90.0));
        assert!(down.iter().any(|at| *at < 20.0) && down.iter().any(|at| *at > 80.0));
    }
    let near = all(&page, ".near i", "style");
    let trails = all(&page, ".trails i", "style");
    assert!(!trails.is_empty() && trails.len() < near.len());
    assert!(trails.iter().all(|trail| near.contains(trail)));
}
