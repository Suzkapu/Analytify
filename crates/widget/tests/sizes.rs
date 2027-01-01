//! Every size has a look of its own, and nothing is cut off in any of them.

#[allow(dead_code)]
mod music;

use analytify_core::Period;

use analytify_widget::{Frame, Kind, Music, Part};
use music::*;
use std::collections::HashSet;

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
            assert!(logo || parts.iter().any(says), "{}: {design:?}", view.name);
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
