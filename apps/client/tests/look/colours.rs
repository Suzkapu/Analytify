//! Where the colour of the palette shows, and that text stays readable next to it.
use super::{DESKTOP, PHONE, sample, style};
use crate::support::Browser;

/// A tint of the colour was too weak to see at a glance.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_current_choice_is_filled_with_the_colour() {
    let mut page = sample(PHONE);
    page.settle();
    for bar in [".bottom", ".segmented"] {
        let spot = format!(
            "(r=>[r.x+r.width/2, r.bottom-5])(document.querySelector('{bar} > :is([aria-current],[aria-pressed=true])').getBoundingClientRect())"
        );
        let shown = page.pixel(&spot);
        let off = shown
            .iter()
            .zip([30.0, 215.0, 96.0])
            .map(|(a, b)| (a - b).abs());
        assert!(off.fold(0.0, f64::max) <= 12.0, "{bar}: {shown:?}");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn main_text_is_readable_even_with_a_dot_behind_it() {
    let mut page = sample(PHONE);
    page.js("document.querySelectorAll('.dots i').forEach(e=>e.style.visibility='hidden');
        document.querySelector('.dots').style.background='var(--dot)';
        document.querySelector('.dots').style.opacity=getComputedStyle(document.querySelector('.dots .near i')).opacity");
    page.contrast(".ranking .item:nth-child(2) .entry strong");
}

/// Colour, light and shadow of what is chosen. `lit` is what carries the light.
fn chosen(page: &mut Browser, control: &str, lit: [&str; 2]) -> serde_json::Value {
    page.settle();
    let [part, pseudo] = lit;
    page.js(&format!(
        "((c,l)=>[c.color,l.backgroundImage,l.backgroundColor,l.boxShadow])(
            getComputedStyle(document.querySelector('{control}')),
            getComputedStyle(document.querySelector('{part}'),'{pseudo}'))"
    ))
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn settings_look_chosen_like_every_other_page() {
    for (size, bar) in [(PHONE, ".bottom"), (DESKTOP, ".tabs")] {
        let mut page = sample(size);
        let tab = format!("{bar} [aria-current]");
        let expected = chosen(&mut page, &tab, [bar, "::before"]);
        assert!(expected[1].as_str().unwrap().contains("gradient"));

        let button = ".top-end [aria-current]";
        page.js("document.querySelector('.top-end a').click()");
        page.wait(&format!("!!document.querySelector('{button}')"));
        assert_eq!(chosen(&mut page, button, [button, ""]), expected, "{bar}");
        let line = style(&mut page, &format!("{button} .icon"), "stroke-width");
        assert_eq!(line, "2.3px", "as bold as in the bar of a phone");
        let ring = style(&mut page, button, "border-top-width");
        assert_eq!(ring, "0px", "{bar}: a gap between the light and its shadow");

        if size == PHONE {
            page.js("document.querySelector('.top-start button, .top button.icon-button').click()");
            let entry = ".menu [aria-current]";
            page.wait(&format!("!!document.querySelector('{entry}')"));
            assert_eq!(chosen(&mut page, entry, [entry, ""]), expected, "menu");
        }
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_name_of_the_current_page_is_readable_on_the_filled_colour() {
    let mut page = sample(PHONE);
    page.contrast_in_place(".bottom .destination[aria-current] span");
    page.contrast_in_place(".segmented [aria-pressed=true]");
    page.click("Open menu");
    page.wait("!!document.querySelector('.menu .destination[aria-current]')");
    page.contrast_in_place(".menu .destination[aria-current] span");
}
