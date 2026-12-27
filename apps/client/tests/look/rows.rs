//! The choices and the search above a list, measured in Chrome.
use super::{DESKTOP, PHONE, place, sample};
use crate::support::Browser;

/// Left, top, right and bottom of every control above the list.
fn controls(page: &mut Browser, selector: &str) -> Vec<[f64; 4]> {
    let places = page.js(&format!(
        "[...document.querySelectorAll({selector:?})].map(e=>e.getBoundingClientRect()).map(r=>[r.left,r.top,r.right,r.bottom])"
    ));
    serde_json::from_value(places).expect("places on the screen")
}

const STATS: &str = ".page .segmented, .choices > *, .page .search";
const PLAYLISTS: &str = ".library-bar > .anchor, .page .search";

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_computer_shows_the_controls_above_a_list_in_one_row() {
    let mut page = sample(DESKTOP);
    for (name, selector, count) in [("Stats", STATS, 5), ("Playlists", PLAYLISTS, 3)] {
        page.click(name);
        page.expect_page(&format!("/{}", name.to_lowercase()), name);
        for width in [1080, 1320, 1440] {
            page.resize(width, 944);
            page.settle();
            let row = controls(&mut page, selector);
            assert_eq!(row.len(), count, "{name}");
            for pair in row.windows(2) {
                let [before, after] = [pair[0], pair[1]];
                assert!(before[2] <= after[0], "{name}, width {width}: {row:?}");
                let middles = [before, after].map(|place| (place[1] + place[3]) / 2.0);
                assert!(
                    (middles[0] - middles[1]).abs() < 1.0,
                    "{name}, width {width}: {row:?}"
                );
            }
        }
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_phone_gives_the_search_a_line_of_its_own() {
    let mut page = sample(PHONE);
    for (name, selector) in [("Stats", STATS), ("Playlists", PLAYLISTS)] {
        page.click(name);
        page.expect_page(&format!("/{}", name.to_lowercase()), name);
        let all = controls(&mut page, selector);
        let (search, others) = all.split_last().unwrap();
        assert!(
            others.iter().all(|other| other[3] <= search[1]),
            "{name}: {all:?}"
        );
        let [left, _, width, _] = place(&mut page, ".page");
        assert!((search[0] - left).abs() < 1.0, "{name}: {all:?}");
        assert!((search[2] - left - width).abs() < 1.0, "{name}: {all:?}");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_menus_above_playlists_stay_in_a_narrow_window() {
    let mut page = sample((1080, 944));
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    for menu in [1, 2] {
        page.js(&format!(
            "document.querySelectorAll('.library-bar > .anchor > button')[{menu}-1].click()"
        ));
        page.wait("!!document.querySelector('.library-bar .popover')");
        page.settle();
        let [left, _, width, _] = place(&mut page, ".library-bar .popover");
        assert!(
            left >= 0.0 && left + width <= 1080.0,
            "menu {menu}: {left}, {width}"
        );
        page.click("Close");
        page.wait("!document.querySelector('.library-bar .popover')");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_choices_of_stats_stay_on_one_line_on_a_phone() {
    let mut page = sample(PHONE);
    for language in ["De", "En"] {
        page.js(&format!(
            "window.before=true;localStorage.setItem('analytify.preferences',JSON.stringify({{language:{language:?}}}))"
        ));
        page.reload();
        page.wait("!window.before && !!document.querySelector('.ranking .entry strong')");
        for comparing in [false, true] {
            if comparing {
                page.js("document.querySelector('.choices > button').click()");
                page.wait("document.querySelectorAll('.choices > .anchor').length===3");
            }
            // The bar for scrolling takes 15 pixels here, on a phone it takes none. The font on
            // GitHub is wider than those of phones, so narrower ones are not measured.
            for width in [417, 445] {
                page.resize(width, 874);
                // Ending the comparison has a line of its own.
                let row = controls(&mut page, ".choices > *:nth-child(-n+3)");
                let place = format!("{language}, comparing {comparing}, width {width}: {row:?}");
                assert_eq!(row.len(), 3, "{place}");
                for [_, top, _, bottom] in &row {
                    assert_eq!(*top, row[0][1], "{place}");
                    assert!(bottom - top < 50.0, "{place}");
                }
            }
        }
    }
}
