//! Where the colour of the palette shows, and that text stays readable next to it.
use super::{DESKTOP, PHONE, sample, style};
use crate::support::Browser;

/// The solid colour is for main actions. What is chosen has a tint of it, also on the settings button.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_current_choice_has_a_tint_of_the_colour() {
    let mut page = sample(PHONE);
    let check = |page: &mut Browser, chosen: &str| {
        page.settle();
        let spot = format!(
            "(r=>[r.x+r.width/2, r.bottom-5])(document.querySelector('{chosen}').getBoundingClientRect())"
        );
        let [red, green, blue] = page.pixel(&spot);
        assert!(green < 110.0, "{chosen} is filled: {red} {green} {blue}");
        assert!(green > red + 8.0, "{chosen} is grey: {red} {green} {blue}");
    };
    check(&mut page, ".bottom > [aria-current]");
    check(&mut page, ".segmented > [aria-pressed=true]");
    page.js("document.querySelector('.top-end a').click()");
    page.wait("!!document.querySelector('.top-end [aria-current]')");
    check(&mut page, ".top-end [aria-current]");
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
fn the_name_of_the_current_page_is_readable_on_its_tint() {
    let mut page = sample(PHONE);
    page.contrast_in_place(".bottom .destination[aria-current] span");
    page.contrast_in_place(".segmented [aria-pressed=true]");
    page.click("Open menu");
    page.wait("!!document.querySelector('.menu .destination[aria-current]')");
    page.contrast_in_place(".menu .destination[aria-current] span");
}
