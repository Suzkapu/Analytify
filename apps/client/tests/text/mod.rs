//! Every page with text twice as large, from a small phone to a wide window.

use crate::support::Browser;
use serde_json::json;

const PAGES: [&str; 22] = [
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
        const text = [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim());
        const acts = e.matches('a, button, input, select, summary');
        if (!text && !acts) continue;
        const r = e.getBoundingClientRect(), s = getComputedStyle(e);
        if (r.width < 2 || r.height < 2 || s.clipPath !== 'none') continue;
        if ((r.left < -1 || r.right > wide + 1) && !scrolls(e)) lost.push(`outside: ${name(e)}`);
        // Letters below each other instead of words.
        const word = Math.max(...(e.innerText || '').split(/\s/).map((w) => w.length));
        if (text && word > 5 && r.width < 2.4 * parseFloat(s.fontSize)) lost.push(`squeezed: ${name(e)}`);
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
