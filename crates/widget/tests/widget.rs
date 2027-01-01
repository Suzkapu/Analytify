//! What stands on the home screen, for every list and also when something is missing.

#[allow(dead_code)]
mod music;

use analytify_core::{Coverage, CoverageResult, Date, Moment, Period, SourceId};
use analytify_stage::ranking;
use analytify_ui::{Language, Preferences, WidgetList};
use analytify_widget::{Chart, Kind, Music, Part, widget};
use music::*;
use std::rc::Rc;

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

/// Many artists come without a genre. That is no one's top genre.
#[test]
fn a_missing_genre_is_never_the_first() {
    let mut music = full();
    for artist in music.artists[0].now.entries.iter_mut().skip(3) {
        Rc::make_mut(artist).genres = Some(vec![]);
    }
    let widget = draw(&music);
    let rows = shown(&widget, "Genres-FourWeeks", (276, 280));
    assert_eq!(rows[1], "Hero 1. Techno / 29 %");
    assert_eq!(rows[3..], ["Row 2. Pop / 14 %", "Row 3. Unknown / 57 %"]);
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
    let mut unknown = log(&[(14, 3), (13, 1)], 13);
    unknown.coverage.clear();
    for days in [unknown, log(&[(14, 3), (13, 1)], 13), log(&[(2, 1)], 1)] {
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
fn artists_climb_and_genres_have_places_too() {
    let mut music = full();
    let mut before = artists(6);
    before.swap(0, 1);
    before.swap(2, 5);
    music.artists[0].earlier = Some(ranking(today().plus(-7), before));
    let widget = draw(&music);
    let rows = shown(&widget, "Artists-FourWeeks", (276, 280));
    assert_eq!(rows[1], "Hero 1. Lina Nord / ↑ 1 11");
    assert_eq!(rows[3], "Row 2. Ole Quast / ↓ 1 12");
    assert_eq!(rows[4], "Row 3. Ria Bö / ↑ 3 13");
    assert_eq!(rows[8], "Row 7. Jon / New 17");
    let rows = shown(&widget, "Genres-FourWeeks", (276, 280));
    assert_eq!(rows[3], "Row 2. Pop / 29 %");
}

/// Android looks for the text that can be touched and gives up if there is none.
#[test]
fn what_can_be_touched_has_a_text() {
    let widget = draw(&full());
    let designs = widget.views.iter().flat_map(|v| &v.designs);
    for part in designs.flat_map(|d| all(&d.parts)) {
        assert!(part.turn.is_none() || part.title.is_some(), "{part:?}");
        assert!(part.span.is_none() || part.detail.is_some(), "{part:?}");
        let tile = part.kind == Kind::Tile;
        let more = part.detail.is_some() || part.label.is_some() || part.rank.is_some();
        assert!(!(tile && more), "{part:?}");
    }
}

#[test]
fn a_short_list_leads_to_the_whole_one() {
    let widget = draw(&full());
    let most = all(&at(view(&widget, "Songs-OneYear"), 534, 645).parts);
    let below = most.iter().filter(|part| part.kind == Kind::Subheading);
    let below: Vec<_> = below.map(|part| part.turn.as_deref()).collect();
    let wanted = ["Artists-OneYear", "Genres-OneYear", "Plays"];
    assert_eq!(below, wanted.map(Some));
}

#[test]
fn two_known_days_are_enough_for_a_chart() {
    let music = Music {
        log: Some(log(&[(14, 3), (13, 1)], 12)),
        ..full()
    };
    let widget = draw(&music);
    assert!(has(at(view(&widget, "Plays"), 276, 280), Kind::Day));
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
