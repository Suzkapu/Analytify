//! What stands on the home screen, for every size and also when something is missing.

use analytify_core::{
    Artist, Coverage, CoverageResult, Date, Moment, Period, PlayLog, SourceId, Track,
};
use analytify_stage::{artist, play, ranking, song};
use analytify_ui::{Background, Language, Palette, Preferences, Theme, WidgetList};
use analytify_widget::{
    Chart, Design, Frame, Kind, Listed, Music, Part, View, Widget, fitting, widget,
};
use serde_json::Value;
use std::{collections::HashSet, rc::Rc};

const TITLES: [&str; 7] = [
    "Hafenkran",
    "Regenbogen",
    "Kettenkarussell",
    "Zimtstern",
    "Leuchtboje",
    "Kiesweg",
    "Nordwand",
];

fn today() -> Date {
    Date::new(2026, 5, 14)
}

/// Every picture has a number of its own.
fn painted(title: &str, by: &str, seed: u32) -> Rc<Track> {
    let mut track = (*song(title, &[by])).clone();
    let album = Rc::make_mut(&mut track.album);
    album.art.seed = seed;
    track.url = Some(format!("https://open.spotify.com/track/{seed}"));
    Rc::new(track)
}

fn songs(count: usize) -> Vec<Rc<Track>> {
    let titles = TITLES.iter().take(count).zip(1..);
    titles
        .map(|(title, seed)| painted(title, "Lina Nord", seed))
        .collect()
}

fn artists(count: usize) -> Vec<Rc<Artist>> {
    let names = [
        "Lina Nord",
        "Ole Quast",
        "Ria Bö",
        "Tamo",
        "Fenn",
        "Ilvy",
        "Jon",
    ];
    let genres: [&[&str]; 4] = [&["Techno"], &["Techno"], &["Pop"], &[]];
    let all = names
        .iter()
        .zip(genres.iter().cycle())
        .zip(11..)
        .take(count);
    all.map(|((name, genres), seed)| {
        let mut one = (*artist(name, Some(genres))).clone();
        one.art.seed = seed;
        one.url = Some(format!("https://open.spotify.com/artist/{seed}"));
        Rc::new(one)
    })
    .collect()
}

/// What was played on the last days, newest first, and since when it was recorded.
fn log(days: &[(u32, usize)], since: u32) -> PlayLog {
    let track = painted("Zuletzt", "Ole Quast", 21);
    let start = Moment::new(Date::new(2026, 5, since), 0, 0);
    let recorded = Coverage {
        source: SourceId::Sample,
        start,
        end: Moment::new(today(), 12, 0),
        result: CoverageResult::Recorded,
    };
    let plays = days.iter().flat_map(|(day, count)| {
        let at = |n| Moment::new(Date::new(2026, 5, *day), 9, 5 + n as u16);
        (0..*count).map(move |n| at(n)).map(|at| play(&track, at))
    });
    PlayLog::new(plays.collect(), vec![recorded], Moment::new(today(), 12, 0))
}

fn listed<T>(period: Period, entries: Vec<Rc<T>>) -> Listed<T> {
    let mut now = ranking(today(), entries);
    now.period = period;
    Listed { now, earlier: None }
}

fn full() -> Music {
    Music {
        songs: Period::ALL.map(|period| listed(period, songs(7))).into(),
        artists: Period::ALL.map(|period| listed(period, artists(7))).into(),
        log: Some(log(&[(14, 2), (13, 4), (11, 1)], 9)),
        today: today(),
        genres: true,
        sample: false,
    }
}

fn nothing() -> Music {
    Music {
        songs: vec![],
        artists: vec![],
        log: None,
        ..full()
    }
}

fn draw(music: &Music) -> Widget {
    widget(music, &Preferences::default(), Language::En).expect("there is music")
}

fn view<'a>(widget: &'a Widget, name: &str) -> &'a View {
    let found = widget.views.iter().find(|view| view.name == name);
    found.unwrap_or_else(|| panic!("no {name} in {:?}", names(widget)))
}

fn names(widget: &Widget) -> Vec<&str> {
    widget.views.iter().map(|view| view.name.as_str()).collect()
}

/// Every part of a design, also the ones inside others.
fn all(parts: &[Part]) -> Vec<&Part> {
    let mut found = Vec::new();
    for part in parts {
        found.push(part);
        found.extend(all(&part.parts));
    }
    found
}

fn at(view: &View, width: u32, height: u32) -> &Design {
    fitting(&view.designs, width, height)
}

fn has(design: &Design, kind: Kind) -> bool {
    all(&design.parts).iter().any(|part| part.kind == kind)
}

fn part(design: &Design, kind: Kind) -> &Part {
    let found = all(&design.parts)
        .into_iter()
        .find(|part| part.kind == kind);
    found.unwrap_or_else(|| panic!("no {kind:?} in {design:?}"))
}

/// Everything a design says, one part in a line. The numbers at the end are its pictures.
fn outline(widget: &Widget, design: &Design) -> Vec<String> {
    let line = |part: &Part| {
        let rank = part.rank.map(|rank| format!("{rank}."));
        let texts = [&part.title, &part.detail, &part.label];
        let texts = texts.into_iter().flatten().cloned();
        let seeds = part.pictures.iter().map(|&at| widget.pictures[at].seed);
        let mut words = vec![format!("{:?}", part.kind)];
        words.extend(rank);
        words.push(texts.collect::<Vec<_>>().join(" / "));
        words.extend(seeds.map(|seed| seed.to_string()));
        words.extend(part.fits.map(|fits| format!("fits {fits}")));
        words.retain(|word| !word.is_empty());
        words.join(" ")
    };
    all(&design.parts).into_iter().map(line).collect()
}

fn shown(widget: &Widget, name: &str, size: (u32, u32)) -> Vec<String> {
    outline(widget, at(view(widget, name), size.0, size.1))
}

fn choose(change: impl FnOnce(&mut Preferences)) -> Preferences {
    let mut prefs = Preferences::default();
    change(&mut prefs);
    prefs
}

#[test]
fn every_list_has_a_view_for_each_period() {
    assert_eq!(
        names(&draw(&full())),
        [
            "Songs-FourWeeks",
            "Songs-SixMonths",
            "Songs-OneYear",
            "Artists-FourWeeks",
            "Artists-SixMonths",
            "Artists-OneYear",
            "Genres-FourWeeks",
            "Genres-SixMonths",
            "Genres-OneYear",
            "Plays",
        ]
    );
}

#[test]
fn the_settings_choose_what_comes_first() {
    let prefs = choose(|prefs| {
        prefs.widget.show(WidgetList::Songs, false);
        prefs.widget.show(WidgetList::Genres, false);
        prefs.widget.period = Period::SixMonths;
    });
    let widget = widget(&full(), &prefs, Language::En).unwrap();
    let wanted = [
        "Artists-SixMonths",
        "Artists-OneYear",
        "Artists-FourWeeks",
        "Plays",
    ];
    assert_eq!(names(&widget), wanted);
    let text = widget.to_text();
    assert!(!text.contains("Top songs") && !text.contains("Techno") && !text.contains("Hafenkran"));
}

/// A phone refuses a widget with more than 16 sizes.
#[test]
fn every_size_has_a_look_of_its_own_and_a_phone_takes_them_all() {
    let widget = draw(&full());
    for view in &widget.views {
        assert!(view.designs.len() <= 16, "{}", view.name);
        let sizes: HashSet<_> = view.designs.iter().map(|d| (d.width, d.height)).collect();
        assert_eq!(sizes.len(), view.designs.len());
        // The first one has to be the smallest, for a place that is smaller than all of them.
        let smallest = &view.designs[0];
        assert!(
            view.designs
                .iter()
                .all(|d| d.width >= smallest.width && d.height >= smallest.height)
        );
    }
    let songs = view(&widget, "Songs-FourWeeks");
    let looks: HashSet<_> = songs.designs.iter().map(|d| outline(&widget, d)).collect();
    assert_eq!(looks.len(), songs.designs.len());
}

/// The least height of what stands below each other, as in the layouts for Android.
fn needs(parts: &[Part]) -> u32 {
    let least = |part: &Part| match part.kind {
        Kind::Row | Kind::RowText => 42,
        Kind::Stacked => 48,
        Kind::List => part.fits.unwrap() as u32 * needs(&part.parts[..1]),
        Kind::Hero => 68,
        Kind::Heading => 30,
        Kind::Subheading => 28,
        Kind::Caption => 18,
        Kind::Tiles => 68,
        Kind::PosterTop => 90 + 42,
        Kind::Mosaic => 146,
        Kind::Poster => 60,
        Kind::Cover => 20,
        Kind::Line | Kind::LineWide => 30,
        Kind::Columns => part.parts.iter().map(|c| needs(&c.parts)).max().unwrap(),
        Kind::Shelf | Kind::Tile | Kind::Day | Kind::Column => 0,
    };
    parts.iter().map(least).sum::<u32>()
}

#[test]
fn nothing_is_ever_wider_or_higher_than_its_place() {
    for music in [
        full(),
        Music {
            log: Some(log(&[(14, 3)], 14)),
            ..full()
        },
    ] {
        for view in &draw(&music).views {
            for design in &view.designs {
                let around = if design.frame == Frame::Slim { 14 } else { 24 };
                let most = design.height - around;
                assert!(needs(&design.parts) <= most, "{}: {design:?}", view.name);
            }
        }
    }
}

/// The widget of a high place had wide gaps between five songs.
#[test]
fn a_high_place_is_filled_by_a_list_that_goes_on() {
    for view in &draw(&full()).views {
        for (width, height) in [(534, 645), (276, 480), (276, 900), (130, 480), (203, 480)] {
            let design = at(view, width, height);
            assert!(has(design, Kind::List), "{} {width}x{height}", view.name);
        }
    }
    let many: Vec<_> = (0..50)
        .map(|n| painted(&format!("Lied {n}"), "Tamo", n))
        .collect();
    let music = Music {
        songs: vec![listed(Period::FourWeeks, many)],
        ..nothing()
    };
    let widget = draw(&music);
    let list = part(at(&widget.views[0], 276, 480), Kind::List);
    let ranks: Vec<_> = list.parts.iter().filter_map(|row| row.rank).collect();
    assert_eq!(ranks, (2..=15).collect::<Vec<_>>());
}

/// A home screen with five columns, as wide and high as most phones make them.
fn five_columns(cells: (u32, u32)) -> (u32, u32) {
    (
        73 * cells.0 - 16,
        [85, 180, 280, 380, 480][cells.1 as usize - 1],
    )
}

/// Bigger cells on a home screen with four columns.
fn four_columns(cells: (u32, u32)) -> (u32, u32) {
    (90 * cells.0 - 16, 102 * cells.1 - 16)
}

/// On usual home screens there is a design for every size from 1x1 to 5x5 that uses most of it.
#[test]
fn usual_sizes_get_a_design_that_is_not_much_smaller() {
    let widget = draw(&full());
    let songs = view(&widget, "Songs-FourWeeks");
    for columns in 1..=5 {
        for rows in 1..=5 {
            for (width, height) in [five_columns((columns, rows)), four_columns((columns, rows))] {
                let design = at(songs, width, height);
                let size = (design.width, design.height);
                assert!(size.0 <= width && size.1 <= height, "{columns}x{rows}");
                // What is left over belongs to a list that goes on or to a picture that grows.
                let grows = [Kind::List, Kind::Cover, Kind::Poster];
                let grows = grows.into_iter().any(|kind| has(design, kind));
                assert!(grows || height - size.1 < 60, "{columns}x{rows}: {size:?}");
                assert!(width - size.0 < 190, "{columns}x{rows}: {size:?}");
            }
        }
    }
}

#[test]
fn a_place_below_every_size_still_shows_the_cover() {
    assert!(has(at(&draw(&full()).views[0], 1, 1), Kind::Cover));
}

/// Someone who sees a small widget has to know what it is about.
#[test]
fn every_size_says_what_it_is() {
    let widget = draw(&full());
    for view in &widget.views {
        for design in &view.designs {
            let parts = all(&design.parts);
            let logo = parts.iter().any(|p| p.logo || p.kind == Kind::Caption);
            let says = |p: &&Part| {
                p.label
                    .as_deref()
                    .is_some_and(|l| l.starts_with("Top") || l.starts_with("Latest"))
            };
            assert!(
                logo || parts.iter().any(|p| says(p)),
                "{}: {design:?}",
                view.name
            );
        }
    }
    let small = |name, size| shown(&widget, name, size)[0].clone();
    assert_eq!(
        shown(&widget, "Songs-FourWeeks", (57, 85)),
        ["Cover Hafenkran, Lina Nord 1", "Caption #1"]
    );
    assert_eq!(small("Songs-OneYear", (57, 180)), "Caption Top");
    assert_eq!(
        small("Songs-OneYear", (130, 85)),
        "Line Hafenkran / Lina Nord / Top song 1"
    );
    assert_eq!(
        small("Songs-OneYear", (203, 85)),
        "LineWide Hafenkran / Lina Nord / Top song · 1 year 1"
    );
    assert_eq!(
        small("Artists-OneYear", (203, 85)),
        "LineWide Lina Nord / Top artist · 1 year 11"
    );
    assert_eq!(
        small("Genres-OneYear", (203, 85)),
        "LineWide Techno / 57 % / Top genre · 1 year"
    );
    assert_eq!(
        small("Plays", (203, 85)),
        "LineWide Zuletzt / Ole Quast / Latest 21"
    );
    assert_eq!(small("Songs-OneYear", (130, 180)), "Heading Top song");
    assert_eq!(small("Plays", (57, 85)), "Cover Zuletzt, Ole Quast 21");
    assert_eq!(shown(&widget, "Plays", (57, 85))[1], "Caption");
}

#[test]
fn every_part_has_its_own_text_and_picture() {
    let widget = draw(&full());
    let songs = |width, height| shown(&widget, "Songs-FourWeeks", (width, height));
    assert_eq!(
        songs(300, 56)[1..],
        [
            "Shelf Regenbogen, Lina Nord 2",
            "Shelf Kettenkarussell, Lina Nord 3"
        ]
    );
    assert_eq!(
        songs(260, 165)[..7],
        [
            "Heading Top songs / 4 weeks",
            "Columns",
            "Column",
            "Poster Hafenkran / Lina Nord 1",
            "Column",
            "List fits 2",
            "RowText 2. Regenbogen / Lina Nord 2",
        ]
    );
    assert_eq!(
        songs(190, 250)[1..4],
        [
            "Mosaic 1 2 3 4 5 6",
            "List fits 1",
            "RowText 1. Hafenkran / Lina Nord 1"
        ]
    );
    let both = songs(330, 250);
    assert_eq!(
        both[..5],
        [
            "Columns",
            "Column",
            "Heading Top songs / 4 weeks",
            "List fits 4",
            "Row 1. Hafenkran / Lina Nord 1"
        ]
    );
    assert_eq!(
        both[11..15],
        [
            "Column",
            "Heading Top artists",
            "List fits 4",
            "Row 1. Lina Nord 11"
        ]
    );
    let most = songs(534, 645);
    assert_eq!(
        most[..4],
        [
            "Heading Top songs / 4 weeks",
            "Hero 1. Hafenkran / Lina Nord 1",
            "List fits 3",
            "Row 2. Regenbogen / Lina Nord 2"
        ]
    );
    assert_eq!(
        most[9..],
        [
            "Subheading Top artists",
            "Tiles",
            "Tile Lina Nord 11",
            "Tile Ole Quast 12",
            "Tile Ria Bö 13",
            "Tile Tamo 14",
            "Tile Fenn 15",
            "Tile Ilvy 16",
            "Subheading Top genres",
            "Tiles",
            "Tile Techno",
            "Tile Pop",
            "Tile Unknown",
            "Subheading Plays per day",
            "Tiles",
            "Day Fr / –",
            "Day Sa / –",
            "Day Su / 0",
            "Day Mo / 1",
            "Day Tu / 0",
            "Day We / 4",
            "Day Th / 2",
        ]
    );
}

#[test]
fn artists_are_round_and_songs_are_not() {
    let widget = draw(&full());
    for view in &widget.views {
        for part in view.designs.iter().flat_map(|d| all(&d.parts)) {
            let artist = part
                .pictures
                .iter()
                .any(|&at| (11..20).contains(&widget.pictures[at].seed));
            let single = part.pictures.len() == 1;
            assert_eq!(part.round, artist && single, "{part:?}");
        }
    }
}

#[test]
fn genres_are_circles_with_their_shares() {
    let widget = draw(&full());
    // Seven artists: four with Techno, two with Pop and one without any.
    let parts = at(view(&widget, "Genres-FourWeeks"), 276, 280);
    let hero = part(parts, Kind::Hero);
    assert_eq!(
        (hero.title.as_deref(), hero.label.as_deref()),
        (Some("Techno"), Some("57 %"))
    );
    assert_eq!(hero.chart, Some(Chart::Ring(4.0 / 7.0)));
    let rows = part(parts, Kind::List).parts.iter();
    let rows: Vec<_> = rows
        .map(|row| (row.title.as_deref().unwrap(), row.label.as_deref().unwrap()))
        .collect();
    assert_eq!(rows, [("Pop", "29 %"), ("Unknown", "14 %")]);
    let whole = Some(Chart::Donut(vec![4.0 / 7.0, 2.0 / 7.0, 1.0 / 7.0]));
    for (size, kind) in [
        ((57, 85), Kind::Cover),
        ((57, 180), Kind::Cover),
        ((130, 180), Kind::Poster),
        ((203, 280), Kind::Mosaic),
    ] {
        let design = at(view(&widget, "Genres-FourWeeks"), size.0, size.1);
        assert_eq!(part(design, kind).chart, whole, "{size:?}");
    }
    // Circles without names would say nothing.
    let strip = at(view(&widget, "Genres-FourWeeks"), 330, 85);
    assert!(!has(strip, Kind::Shelf));
}

#[test]
fn genres_stay_away_without_every_answer_or_the_right_to_show_them() {
    let mut music = full();
    Rc::make_mut(&mut music.artists[0].now.entries[3]).genres = None;
    let widget = draw(&music);
    assert!(!names(&widget).contains(&"Genres-FourWeeks"));
    assert!(names(&widget).contains(&"Genres-OneYear"));
    let forbidden = Music {
        genres: false,
        ..full()
    };
    assert!(!draw(&forbidden).to_text().contains("Techno"));
}

#[test]
fn the_days_show_how_much_was_played() {
    let widget = draw(&full());
    let design = at(view(&widget, "Plays"), 276, 280);
    let days: Vec<_> = part(design, Kind::Tiles).parts.iter().collect();
    let bars: Vec<_> = days.iter().map(|day| day.chart.clone().unwrap()).collect();
    assert_eq!(bars, [0.0, 0.0, 0.0, 0.25, 0.0, 1.0, 0.5].map(Chart::Bar));
    assert_eq!(
        part(design, Kind::Heading).detail.as_deref(),
        Some("Plays per day")
    );
    let labels: Vec<_> = days
        .iter()
        .map(|day| day.label.as_deref().unwrap())
        .collect();
    // The recording starts on the 9th, which is not a whole day.
    assert_eq!(labels, ["–", "–", "0", "1", "0", "4", "2"]);
}

#[test]
fn a_day_without_a_recording_has_no_number() {
    let mut music = full();
    let gap = Coverage {
        source: SourceId::Sample,
        start: Moment::new(Date::new(2026, 5, 12), 0, 0),
        end: Moment::new(Date::new(2026, 5, 13), 0, 0),
        result: CoverageResult::Gap,
    };
    music.log.as_mut().unwrap().coverage.push(gap);
    let widget = draw(&music);
    let days = &part(at(view(&widget, "Plays"), 276, 280), Kind::Tiles).parts;
    assert_eq!(days[4].label.as_deref(), Some("–"));
}

/// Spotify only knows the last 50 plays. Without a saved history they often cover a single day.
#[test]
fn a_single_known_day_makes_no_chart() {
    for days in [log(&[(14, 3), (13, 1)], 13), log(&[(2, 1)], 1)] {
        let widget = draw(&Music {
            log: Some(days),
            ..full()
        });
        let plays = at(view(&widget, "Plays"), 276, 280);
        assert!(!has(plays, Kind::Day) && has(plays, Kind::Row));
        let songs = at(&widget.views[0], 534, 645);
        assert!(!has(songs, Kind::Day));
        let recent = all(&songs.parts)
            .into_iter()
            .filter(|p| p.title.as_deref() == Some("Zuletzt"));
        assert!(recent.count() >= 1);
    }
}

#[test]
fn a_play_says_when_it_was() {
    let widget = draw(&full());
    let rows = shown(&widget, "Plays", (203, 180));
    assert_eq!(rows[2], "Row Zuletzt / Ole Quast / 09:06 21");
    assert_eq!(rows[4], "Row Zuletzt / Ole Quast / 13 May 21");
}

#[test]
fn arrows_say_who_climbed_and_fell() {
    let mut music = full();
    let mut before = songs(6);
    before.swap(0, 3);
    music.songs[0].earlier = Some(ranking(today().plus(-7), before));
    let widget = draw(&music);
    let rows = shown(&widget, "Songs-FourWeeks", (276, 280));
    assert_eq!(rows[1], "Hero 1. Hafenkran / Lina Nord / ↑ 3 1");
    assert_eq!(rows[3], "Row 2. Regenbogen / Lina Nord 2");
    assert_eq!(rows[5], "Row 4. Zimtstern / Lina Nord / ↓ 3 4");
    assert_eq!(rows[8], "Row 7. Nordwand / Lina Nord / New 7");
    // Nothing was saved for the other periods.
    assert!(
        !shown(&widget, "Songs-OneYear", (276, 280))
            .concat()
            .contains('↑')
    );
}

#[test]
fn without_the_highlight_all_places_look_the_same() {
    let prefs = choose(|prefs| prefs.highlight_first = false);
    let widget = widget(&full(), &prefs, Language::En).unwrap();
    let rows = shown(&widget, "Songs-FourWeeks", (276, 280));
    assert_eq!(
        rows[1..3],
        ["List fits 4", "Row 1. Hafenkran / Lina Nord 1"]
    );
}

/// Touches lead through all lists and through all periods, and always to a view that exists.
#[test]
fn touches_lead_through_everything() {
    let widget = draw(&full());
    let go = |way: fn(&Part) -> &Option<String>| {
        let mut seen = vec![widget.views[0].name.clone()];
        loop {
            let here = at(view(&widget, seen.last().unwrap()), 276, 280);
            let next = way(part(here, Kind::Heading)).clone().unwrap();
            if next == seen[0] {
                return seen;
            }
            seen.push(next);
            assert!(seen.len() < 20);
        }
    };
    assert_eq!(
        go(|p| &p.turn),
        [
            "Songs-FourWeeks",
            "Artists-FourWeeks",
            "Genres-FourWeeks",
            "Plays"
        ]
    );
    assert_eq!(
        go(|p| &p.span),
        ["Songs-FourWeeks", "Songs-SixMonths", "Songs-OneYear"]
    );
    let year = at(view(&widget, "Artists-OneYear"), 276, 280);
    assert_eq!(
        part(year, Kind::Heading).turn.as_deref(),
        Some("Genres-OneYear")
    );
    for part in widget
        .views
        .iter()
        .flat_map(|v| &v.designs)
        .flat_map(|d| all(&d.parts))
    {
        for to in [&part.turn, &part.span].into_iter().flatten() {
            view(&widget, to);
        }
    }
}

#[test]
fn a_heading_with_nowhere_to_go_can_not_be_touched() {
    let music = Music {
        songs: vec![listed(Period::OneYear, songs(3))],
        ..nothing()
    };
    let widget = draw(&music);
    assert_eq!(names(&widget), ["Songs-OneYear"]);
    let parts = widget.views[0].designs.iter().flat_map(|d| all(&d.parts));
    assert!(
        parts
            .into_iter()
            .all(|p| p.turn.is_none() && p.span.is_none())
    );
}

/// A period that did not arrive is left out, and the other lists lead past it.
#[test]
fn a_missing_period_leads_to_the_one_that_is_there() {
    let mut music = full();
    music.artists.truncate(1);
    let widget = draw(&music);
    let year = at(view(&widget, "Songs-OneYear"), 276, 280);
    assert_eq!(
        part(year, Kind::Heading).turn.as_deref(),
        Some("Artists-FourWeeks")
    );
}

/// Rows lead to Spotify. Everything else opens the app, so that there is always a way to it.
#[test]
fn rows_open_their_page_and_the_rest_opens_the_app() {
    let widget = draw(&full());
    for part in widget
        .views
        .iter()
        .flat_map(|v| &v.designs)
        .flat_map(|d| all(&d.parts))
    {
        let row = matches!(
            part.kind,
            Kind::Row | Kind::RowText | Kind::Hero | Kind::Tile
        );
        let wanted = row && part.chart.is_none();
        assert_eq!(part.link.is_some(), wanted, "{part:?}");
    }
    let songs = part(at(&widget.views[0], 276, 280), Kind::Hero);
    assert_eq!(
        songs.link.as_deref(),
        Some("https://open.spotify.com/track/1")
    );
}

#[test]
fn it_speaks_german_and_says_what_is_invented() {
    let heading = |music: &Music, l| {
        let widget = widget(music, &Preferences::default(), l).unwrap();
        shown(&widget, "Songs-FourWeeks", (276, 280))[0].clone()
    };
    let mut music = full();
    assert_eq!(
        heading(&music, Language::De),
        "Heading Top-Songs / 4 Wochen"
    );
    // Invented music must never look like someone's own.
    music.sample = true;
    assert_eq!(
        heading(&music, Language::En),
        "Heading Top songs / Sample · 4 weeks"
    );
    let widget = draw(&music);
    assert_eq!(
        shown(&widget, "Plays", (276, 280))[0],
        "Heading Last played / Sample"
    );
    assert!(shown(&widget, "Plays", (203, 85))[0].contains("Latest · Sample"));
}

#[test]
fn without_anything_there_is_no_widget() {
    assert!(widget(&nothing(), &Preferences::default(), Language::En).is_none());
    // Only what nobody wants to see is there.
    let prefs = choose(|prefs| {
        for list in [WidgetList::Artists, WidgetList::Genres, WidgetList::Plays] {
            prefs.widget.show(list, false);
        }
    });
    let music = Music {
        songs: vec![],
        ..full()
    };
    assert!(widget(&music, &prefs, Language::En).is_none());
}

#[test]
fn a_single_song_leaves_no_empty_places() {
    let music = Music {
        songs: vec![listed(Period::FourWeeks, songs(1))],
        ..nothing()
    };
    let widget = draw(&music);
    for design in &widget.views[0].designs {
        for part in all(&design.parts) {
            let holds = matches!(
                part.kind,
                Kind::Columns | Kind::Column | Kind::List | Kind::Tiles
            );
            assert_eq!(holds, !part.parts.is_empty(), "{part:?}");
            assert!(
                holds || part.title.is_some() || !part.pictures.is_empty(),
                "{part:?}"
            );
        }
        assert!(!has(design, Kind::Subheading) && !has(design, Kind::Columns));
    }
}

#[test]
fn every_picture_is_named_once_and_found() {
    let widget = draw(&full());
    let files: HashSet<_> = widget.pictures.iter().map(|p| &p.file).collect();
    assert_eq!(files.len(), widget.pictures.len());
    for part in widget
        .views
        .iter()
        .flat_map(|v| &v.designs)
        .flat_map(|d| all(&d.parts))
    {
        assert!(part.pictures.iter().all(|&at| at < widget.pictures.len()));
    }
}

#[test]
fn the_name_of_a_picture_can_not_leave_its_folder() {
    let mut one = (*songs(1)[0]).clone();
    let mut album = (*one.album).clone();
    album.art.image = Some("https://i.example/../../settings.json".into());
    one.album = Rc::new(album);
    let mut widget = draw(&Music {
        songs: vec![listed(Period::FourWeeks, vec![Rc::new(one)])],
        ..full()
    });
    let picture = &mut widget.pictures[0];
    assert_eq!(
        picture.url.as_deref(),
        Some("https://i.example/../../settings.json")
    );
    let safe = |file: &str| file.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    assert!(safe(&picture.file), "{}", picture.file);
    // A cover that can't be loaded gives way to a drawn one, and is asked for again next time.
    let before = picture.file.clone();
    picture.give_up();
    assert!(picture.url.is_none() && picture.file != before && safe(&picture.file));
}

#[test]
fn a_cover_is_only_loaded_through_a_safe_connection() {
    let mut one = (*songs(1)[0]).clone();
    let mut album = (*one.album).clone();
    album.art.image = Some("http://i.example/cover".into());
    one.album = Rc::new(album);
    let widget = draw(&Music {
        songs: vec![listed(Period::FourWeeks, vec![Rc::new(one)])],
        ..full()
    });
    assert_eq!(widget.pictures[0].url, None);
}

#[test]
fn it_wears_the_colours_of_the_app() {
    let colors = |prefs: &Preferences| -> Value {
        let widget = widget(&full(), prefs, Language::En).unwrap();
        serde_json::from_str::<Value>(&widget.to_text()).unwrap()["colors"].clone()
    };
    let mut prefs = Preferences {
        palette: Palette::Ember,
        background: Background::Onyx,
        follow_system: false,
        ..Default::default()
    };
    let fixed = colors(&prefs);
    let theme = Theme::new(Palette::Ember, Background::Onyx);
    assert_eq!(fixed["dark"], fixed["light"]);
    assert_eq!(fixed["dark"]["surface"], theme.surface.css());
    assert_eq!(fixed["dark"]["accent"], theme.accent.css());
    assert_eq!(fixed["dark"]["tint"], theme.choice.css());
    assert_eq!(fixed["dark"]["bright"], theme.bright.css());
    prefs.follow_system = true;
    prefs.day_background = Background::Light;
    let both = colors(&prefs);
    let light = Theme::new(Palette::Ember, Background::Light);
    assert_eq!(both["light"]["text"], light.text.css());
    assert_ne!(both["dark"], both["light"]);
}

#[test]
fn the_text_for_android_leaves_out_what_is_empty() {
    let text = draw(&full()).to_text();
    let json: Value = serde_json::from_str(&text).unwrap();
    assert!(!text.contains("null") && !text.contains("[]") && !text.contains("false"));
    let view = &json["views"][0];
    assert_eq!(view["name"], "Songs-FourWeeks");
    let small = &view["designs"][0];
    assert_eq!(small["frame"], "slim");
    assert_eq!(small["parts"][0]["kind"], "cover");
    assert_eq!(small["parts"][0]["pictures"][0], 0);
    let chart = &json["views"][6]["designs"][0]["parts"][0]["chart"];
    assert_eq!(chart["donut"].as_array().unwrap().len(), 3);
    assert!(text.contains(r#""chart":{"bar":"#) && text.contains(r#""chart":{"ring":"#));
    assert!(!json["pictures"][0].as_str().unwrap().is_empty());
}

/// The first place stands on its own colour, so its texts need contrast there too.
#[test]
fn the_first_place_is_readable_in_every_colour() {
    for palette in Palette::ALL {
        for background in Background::ALL {
            let theme = Theme::new(palette, background);
            let colors = [
                (theme.text, theme.choice),
                (theme.quiet, theme.choice),
                (theme.bright, theme.choice),
            ];
            for (text, surface) in colors {
                let contrast = text.contrast(surface);
                assert!(contrast >= 4.5, "{palette:?} {background:?}: {contrast}");
            }
        }
    }
}

/// A name that changed with an update would load every cover again, and two covers with the same
/// name would replace each other.
#[test]
fn a_cover_keeps_its_name() {
    let mut music = full();
    for (song, end) in music.songs[0].now.entries.iter_mut().zip(["a", "b"]) {
        let album = Rc::make_mut(&mut Rc::make_mut(song).album);
        album.art.image = Some(format!("https://i.example/{end}"));
    }
    let widget = draw(&music);
    let covers = widget.pictures.iter().filter(|p| p.url.is_some());
    let covers: Vec<_> = covers.map(|p| p.file.as_str()).collect();
    assert_eq!(covers.len(), 2);
    assert_eq!(covers[0], "cover-03487f84b509201d");
    assert_ne!(covers[0], covers[1]);
}
