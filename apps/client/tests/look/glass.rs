//! The three levels of glass, and text on it.
use super::{DESKTOP, PHONE, place, sample, style};
use crate::support::Browser;
use serde_json::json;

#[test]
#[ignore = "requires Chrome and a release web build"]
fn glass_blurs_what_is_behind_and_has_a_neutral_lit_edge() {
    for (size, bar) in [(PHONE, ".bottom"), (DESKTOP, ".top")] {
        let mut page = sample(size);
        assert!(style(&mut page, bar, "backdrop-filter").contains("blur"));
        assert!(
            style(&mut page, bar, "background-image").contains("rgba(0, 0, 0, 0.4)"),
            "{bar} is not darker than what lies behind it"
        );
        let edge = page.js(&format!(
            "(s=>[s.backgroundImage,s.maskComposite,s.pointerEvents])(getComputedStyle(document.querySelector({bar:?}),'::after'))"
        ));
        assert!(
            edge[0].as_str().unwrap().contains("gradient"),
            "{bar}: {edge}"
        );
        assert!(
            edge[1].as_str().unwrap().contains("exclude"),
            "{bar}: {edge}"
        );
        assert_eq!(edge[2], "none");
        assert_eq!(
            style(&mut page, bar, "border-top-color"),
            "rgba(0, 0, 0, 0)"
        );
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn solid_surfaces_replace_glass_when_it_is_turned_off() {
    let mut page = sample(PHONE);
    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({glass:'Off'}))");
    page.reload();
    page.wait("!!document.querySelector('.bottom')");
    assert_eq!(style(&mut page, ".bottom", "backdrop-filter"), "none");
    let card = style(&mut page, ".search", "background-image");
    assert!(card.contains("gradient"), "{card}");
    assert!(
        !card.contains("rgba"),
        "cards still let dots through: {card}"
    );
}

/// Suz wanted glass on everything. Only what floats over the page blurs what is behind it, because
/// every blurred part has to be computed again for each picture while the page scrolls.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn everything_is_made_of_glass_and_only_floating_parts_blur() {
    let pages = [
        ("/stats", ".tiles .item.first"),
        ("/stats", ".segmented"),
        ("/stats", ".search"),
        ("/settings", ".setting-tile"),
        ("/settings/appearance", ".panel"),
    ];
    let mut looks = Vec::new();
    for glass in ["Soft", "Clear", "Off"] {
        let mut page = sample(PHONE);
        page.js(&format!(
            "localStorage.setItem('analytify.preferences',JSON.stringify({{glass:{glass:?}}}))"
        ));
        for (path, surface) in pages {
            page.js(&format!("history.replaceState(null,'','{path}')"));
            page.reload();
            page.wait(&format!("!!document.querySelector({surface:?})"));
            let rim = style(&mut page, surface, "box-shadow");
            assert_eq!(rim.contains("inset"), glass != "Off", "{surface}: {rim}");
            assert_eq!(style(&mut page, surface, "backdrop-filter"), "none");
            looks.push((glass, path, surface, rim));
            let blurred = page.js("[...document.querySelectorAll('.app *')].filter(e=>getComputedStyle(e).backdropFilter.includes('blur')).length");
            assert!(blurred.as_u64().unwrap() <= 1, "{glass} {path}: {blurred}");
        }
        let button = style(
            &mut page,
            ".page-head button, .segmented",
            "background-image",
        );
        assert!(button.contains("gradient"), "{button}");
    }
    let (soft, full) = (&looks[..pages.len()], &looks[pages.len()..]);
    for (soft, full) in soft.iter().zip(full) {
        assert_ne!(soft.3, full.3, "{}: both levels look the same", soft.2);
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_details_of_a_song_lie_on_glass_only_where_they_float() {
    for (size, floats) in [(PHONE, true), (DESKTOP, false)] {
        let mut page = sample(size);
        page.js("document.querySelectorAll('.ranking .item .entry')[1].click()");
        page.wait("!!document.querySelector('.details')");
        let filter = style(&mut page, ".details", "backdrop-filter");
        assert_eq!(filter.contains("blur"), floats, "{size:?}: {filter}");
        page.contrast_in_place(".details h2");
    }
}

/// Suz looked for it under Appearance. Accessibility still leads there.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn glass_is_chosen_under_appearance_and_accessibility_leads_there() {
    let mut page = sample(PHONE);
    let levels = "[...document.querySelectorAll('.segmented button')].filter(b=>['Full','Soft','Off'].includes(b.innerText)).length";
    page.js("history.replaceState(null,'','/settings/accessibility')");
    page.reload();
    page.wait("[...document.querySelectorAll('h2')].some(h=>h.innerText==='Text size')");
    assert_eq!(page.js(levels), 0);
    page.js("document.querySelector('.panel a[href^=\"/settings/appearance\"]').click()");
    page.expect_page("/settings/appearance", "Glass");
    assert_eq!(page.js(levels), 3);
    let [_, top, _, _] = place(
        &mut page,
        "[role=group][aria-label='Glass'], .segmented[aria-label='Glass']",
    );
    assert!(
        top < f64::from(PHONE.1),
        "starts at {top}, below the screen"
    );
}

/// A list has many cards, and the Linux app draws all of them on the processor for every picture while
/// it scrolls. Inset shadows on them took a fifth of that time, two lines in the background do not.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn cards_of_a_list_shine_without_a_shadow() {
    let mut looks = Vec::new();
    for glass in ["Soft", "Clear", "Off"] {
        let mut page = sample(PHONE);
        page.js(&format!(
            "localStorage.setItem('analytify.preferences',JSON.stringify({{glass:{glass:?}}}))"
        ));
        page.reload();
        let card = ".tiles .item:nth-child(2)";
        page.wait(&format!("!!document.querySelector({card:?})"));
        assert_eq!(style(&mut page, card, "box-shadow"), "none");
        looks.push(style(&mut page, card, "background-image"));
    }
    assert_eq!(
        looks[0].matches("linear-gradient").count(),
        3,
        "{}",
        looks[0]
    );
    assert_ne!(looks[0], looks[1]);
    assert!(!looks[2].contains("rgba(255"), "still shines: {}", looks[2]);
}

/// How much of what lies behind the bar still shows, from 0 to 1.
fn shows_through(page: &mut Browser, bar: &str) -> f64 {
    let layers = style(page, bar, "background-image");
    let alpha = |color: &str| -> f64 {
        let inside = color.split(')').next().unwrap_or_default();
        let last = inside.rsplit(['/', ',']).next().unwrap_or_default();
        last.trim().parse().expect("an alpha value")
    };
    let first = layers.split("srgb ").nth(1).expect("the glass");
    let shade = layers.rsplit("rgba(").next().expect("the shade");
    (1.0 - alpha(first)) * (1.0 - alpha(shade))
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn full_glass_lets_much_more_through_than_the_soft_one_at_the_start() {
    for (size, bar) in [(PHONE, ".bottom"), (DESKTOP, ".top")] {
        let mut page = sample(size);
        let soft = shows_through(&mut page, bar);
        assert!((0.12..0.14).contains(&soft), "{bar}: {soft}");
        page.js("history.replaceState(null,'','/settings/appearance')");
        page.reload();
        page.wait("[...document.querySelectorAll('button')].some(b=>b.innerText==='Full')");
        page.click("Full");
        page.wait("!!document.querySelector('.app.glass-full')");
        let full = shows_through(&mut page, bar);
        assert!(full >= soft * 1.6, "{bar}: {full} instead of {soft}");
        // A smaller blur keeps shapes recognisable and is quicker to draw.
        assert!(style(&mut page, bar, "backdrop-filter").contains("blur(8px)"));
        page.reload();
        page.wait("!!document.querySelector('.app.glass-full')");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn navigation_is_readable_over_every_cover() {
    use analytify_ui::{Background, Glass, Palette};
    let mut page = sample(PHONE);
    let looks = [
        (Palette::Spotify, Background::Dark),
        (Palette::Iris, Background::Light),
        (Palette::Ember, Background::Ash),
        (Palette::Ocean, Background::Onyx),
    ];
    for ((palette, background), glass) in looks
        .into_iter()
        .flat_map(|look| [(look, Glass::Soft), (look, Glass::Full)])
    {
        let prefs =
            json!({"palette":palette,"background":background,"glass":glass,"less_motion":true});
        page.js(&format!(
            "localStorage.setItem('analytify.preferences',JSON.stringify({prefs}))"
        ));
        page.js("history.replaceState(null,'','/playlists')");
        page.reload();
        page.wait("!!document.querySelector('.tiles .cover')");
        // The brightest and the darkest thing a cover can be.
        for cover in ["#fff", "#000", "#ffe600"] {
            page.js(&format!("document.querySelectorAll('.tiles .item').forEach(e=>{{e.style.background={cover:?};e.querySelector('.cover').style.visibility='hidden'}})"));
            eprintln!("{palette:?} {background:?} {glass:?} over {cover}");
            for n in 1..=5 {
                page.contrast_in_place(&format!(
                    ".bottom .destination:nth-child({n}) span:not(.badge)"
                ));
            }
        }
    }
}
