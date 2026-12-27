//! Where the colour of the palette shows, and that text stays readable next to it.
use super::{PHONE, sample};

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
