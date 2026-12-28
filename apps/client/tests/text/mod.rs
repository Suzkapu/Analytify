//! Every page with text twice as large, from a small phone to a wide window.

use crate::support::Browser;
use serde_json::json;

const PAGES: [&str; 23] = [
    "/stats",
    "/history",
    "/playlists",
    "/playlists/night",
    "/compare",
    "/friends",
    "/sharing",
    "/league",
    "/settings",
    "/settings/appearance",
    "/settings/navigation",
    "/settings/legal",
    "/settings/legal?topic=privacy",
    "/settings/accessibility",
    "/settings/account",
    "/settings/sync",
    "/settings/notifications",
    "/settings/privacy",
    "/settings/admin",
    "/legal",
    "/legal/licences",
    "/setup",
    "/nothing",
];

/// Everything on the page that a person can no longer read or reach.
const LOST: &str = r#"(() => {
    const wide = document.documentElement.clientWidth, lost = [];
    const name = (e) => `${e.tagName}.${e.className?.baseVal ?? e.className} "${(e.getAttribute('aria-label') || e.innerText || '').trim().slice(0, 40)}"`;
    if (document.documentElement.scrollWidth > wide)
        lost.push(`page is ${document.documentElement.scrollWidth} wide`);
    // What lies in a row that scrolls sideways can still be reached.
    const scrolls = (e) => { for (let p = e.parentElement; p; p = p.parentElement)
        if (['auto', 'scroll'].includes(getComputedStyle(p).overflowX) && p.scrollWidth > p.clientWidth) return true; };
    for (const e of document.querySelectorAll('.app *')) {
        if (!e.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })) continue;
        if (e.closest('.dots, svg, [aria-hidden=true]')) continue;
        // Only for a screen reader.
        if (e.closest('thead') && getComputedStyle(e.closest('thead')).clipPath !== 'none') continue;
        const text = [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim());
        const acts = e.matches('a, button, input, select, summary');
        if (!text && !acts) continue;
        const r = e.getBoundingClientRect(), s = getComputedStyle(e);
        if (r.width < 2 || r.height < 2 || s.clipPath !== 'none') continue;
        if ((r.left < -1 || r.right > wide + 1) && !scrolls(e)) lost.push(`outside: ${name(e)}`);
        // Letters below each other instead of words.
        const word = Math.max(...(e.innerText || '').split(/\s/).map((w) => w.length));
        if (text && word > 5 && r.width < 2.4 * parseFloat(s.fontSize)) lost.push(`squeezed: ${name(e)}`);
        // A number or the short name of a day stays in one line and in its own place.
        const line = [...e.childNodes].filter((n) => n.nodeType === 3 && /^\s*(\d+|\p{L}{2,3})\s*$/u.test(n.data));
        for (const n of line) {
            const range = document.createRange();
            range.selectNodeContents(n);
            const lines = new Set([...range.getClientRects()].map((r) => Math.round(r.top))).size;
            if (lines > 1 || range.getBoundingClientRect().width > r.width + 1) lost.push(`broken: ${name(e)}`);
        }
        for (let p = e; p && !p.matches('.app'); p = p.parentElement) {
            const c = getComputedStyle(p), b = p.getBoundingClientRect();
            if (!['hidden', 'clip'].includes(c.overflowX) || b.width < 2) continue;
            const own = p === e;
            // A field scrolls its own text.
            if (own && p.matches('input')) break;
            const cut = own ? p.scrollWidth > p.clientWidth + 1 || p.scrollHeight > p.clientHeight + 4
                : r.right > b.right + 1 || r.left < b.left - 1 || r.bottom > b.bottom + 4;
            if (cut) lost.push(`cut off: ${name(e)}${own ? '' : ' by ' + p.className}${c.textOverflow === 'ellipsis' ? ' …' : ''}`);
            break;
        }
    }
    return [...new Set(lost)];
})()"#;

#[test]
#[ignore = "requires Chrome and a release web build"]
fn every_page_stays_readable_with_double_text() {
    let mut page = Browser::open_with_text(32);
    page.click("Try it with sample data");
    page.wait("!!document.querySelector('.ranking .entry strong')");
    let mut problems = Vec::new();
    for language in ["De", "En"] {
        page.js(&format!(
            "localStorage.setItem('analytify.preferences',JSON.stringify({{language:{language:?}}}))"
        ));
        for path in PAGES {
            page.js("window.before = true");
            page.visit(path);
            page.wait(
                "!window.before && document.querySelector('main')?.innerText.trim().length>20",
            );
            // Not every browser knows how to split German words.
            page.js("document.querySelector('.app').style.hyphens = 'none'");
            for width in [320, 402, 768, 1080, 1440] {
                page.resize(width, 874);
                for lost in page.js(LOST).as_array().unwrap() {
                    let lost = lost.as_str().unwrap();
                    problems.push(format!("{path} at {width} in {language}: {lost}"));
                }
            }
        }
    }
    assert_eq!(json!(problems), json!([]), "{problems:#?}");
}

/// Below ten letters the parts of a table lie below each other. A screen reader still has to announce
/// them as a table, with the names of its columns. Some browsers need the roles for that.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_table_stays_a_table_for_a_screen_reader_on_a_narrow_page() {
    let mut page = Browser::open_with_text(32);
    page.click("Try it with sample data");
    page.wait("!!document.querySelector('.ranking .entry strong')");
    for (path, opener) in [
        ("/settings/privacy", "main"),
        ("/league", ".standings .panel-head button"),
        ("/league", ".item button.entry"),
    ] {
        page.visit(path);
        page.wait(&format!("!!document.querySelector('{opener}')"));
        page.js(&format!("document.querySelector('{opener}').click()"));
        page.wait("!!document.querySelector('table td')");
        let nameless = page.js(
            "[...document.querySelectorAll('table, table :is(thead,tbody,tfoot,tr,th,td)')]
                .filter((e) => !e.role).map((e) => e.outerHTML.slice(0, 80))",
        );
        assert_eq!(nameless, json!([]), "{path} {opener}");
        let mut announced = |width| {
            page.resize(width, 874);
            page.settle();
            let lost = page.js(LOST);
            assert_eq!(lost, json!([]), "{path} {opener} at {width}");
            let tree = page.call("Accessibility.getFullAXTree", json!({}));
            let nodes = tree["nodes"].as_array().unwrap();
            ["table", "columnheader", "row", "cell"].map(|role| {
                nodes
                    .iter()
                    .filter(|node| node["ignored"] == false && node["role"]["value"] == role)
                    .count()
            })
        };
        let wide = announced(1440);
        assert!(wide.iter().all(|count| *count > 0), "{path}: {wide:?}");
        assert_eq!(announced(320), wide, "{path} {opener}");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn every_menu_fits_on_a_phone_with_double_text() {
    let mut page = Browser::open_with_text(32);
    page.click("Try it with sample data");
    page.wait("!!document.querySelector('.ranking .entry strong')");
    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({language:'De'}))");
    let openers =
        "[...document.querySelectorAll('.app [aria-haspopup]')].filter(b=>b.checkVisibility())";
    let (mut problems, mut opened) = (Vec::new(), 0);
    for path in ["/stats", "/history", "/playlists", "/playlists/night"] {
        for width in [320, 402] {
            page.resize(width, 874);
            page.js("window.before = true");
            page.visit(path);
            page.wait(&format!("!window.before && {openers}.length>0"));
            page.js("document.querySelector('.app').style.hyphens = 'none'");
            let count = page.js(&format!("{openers}.length")).as_u64().unwrap();
            for index in 0..count {
                page.js(&format!("{openers}[{index}].click()"));
                page.wait("!!document.querySelector('.popover')");
                page.settle();
                for lost in page.js(LOST).as_array().unwrap() {
                    let lost = lost.as_str().unwrap();
                    problems.push(format!("{path} at {width}, menu {index}: {lost}"));
                }
                opened += 1;
                page.js("document.querySelector('.popover [aria-label=\"Schließen\"]').click()");
                page.wait("!document.querySelector('.popover')");
            }
        }
    }
    assert!(opened > 12, "only {opened} menus");
    assert_eq!(json!(problems), json!([]), "{problems:#?}");
}
