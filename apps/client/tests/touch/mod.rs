//! How quickly the page answers a finger, measured in Chrome on the size of a phone.
use crate::{
    look::{PHONE, place, sample, style},
    support::Browser,
};
use serde_json::json;

fn touch(page: &mut Browser, event: &str, at: Option<(f64, f64)>) {
    let points: Vec<_> = at.iter().map(|(x, y)| json!({"x":x,"y":y})).collect();
    page.call(
        "Input.dispatchTouchEvent",
        json!({"type":event,"touchPoints":points}),
    );
}

fn middle(page: &mut Browser, selector: &str) -> (f64, f64) {
    let [left, top, width, height] = place(page, selector);
    (left + width / 2.0, top + height / 2.0)
}

/// Whether an element gives way right now.
fn gives_way(selector: &str) -> String {
    format!(
        "(s=>s!=='none' && parseFloat(s)<.995)(getComputedStyle(document.querySelector({selector:?})).scale)"
    )
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_control_answers_while_the_finger_is_still_down() {
    let mut page = sample(PHONE);
    page.call(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true}),
    );
    // The browser itself only reacts after the finger has rested or left, which feels slow. Whether the
    // control is marked within the touch itself does not depend on the speed of the computer.
    page.js("window.marked=null; addEventListener('pointerdown',e=>{
            window.marked=e.target.closest('a,button').hasAttribute('data-pressed');
        },{capture:true,once:true}); 0");
    let tab = ".bottom .destination:nth-child(2)";
    let at = middle(&mut page, tab);
    touch(&mut page, "touchStart", Some(at));
    page.wait("window.marked!==null");
    assert_eq!(page.js("window.marked"), true, "marked by the touch itself");
    page.wait(&gives_way(tab));
    // The way there is short as well.
    let time = style(&mut page, tab, "transition-duration");
    let time = time.trim_end_matches('s').parse::<f64>().unwrap() * 1000.0;
    assert!(time <= 80.0, "the tab takes {time} ms to give way");
    assert_eq!(page.js("location.pathname"), "/stats", "before it opens");
    // A slow computer can turn the touch above into a long one, so another one opens the page.
    touch(&mut page, "touchCancel", None);
    touch(&mut page, "touchStart", Some(at));
    touch(&mut page, "touchEnd", None);
    page.expect_page("/history", "Listening history");
    page.wait(&format!("!({})", gives_way(tab)));
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn scrolling_over_a_card_does_not_press_it() {
    let mut page = sample(PHONE);
    page.call(
        "Emulation.setTouchEmulationEnabled",
        json!({"enabled":true}),
    );
    let card = ".ranking .item:nth-child(2) .entry";
    // The test decides when the moment is over that a finger gets to move first. On a busy computer it
    // would otherwise be over before the finger has moved.
    page.js("window.moments=new Map(); {
            const [start,stop]=[window.setTimeout,window.clearTimeout];
            let last=0;
            window.setTimeout=(then,time,...given)=>{
                if(time!==60) return start(then,time,...given);
                moments.set(--last,()=>then(...given));
                return last;
            };
            window.clearTimeout=id=>{ moments.delete(id) || stop(id) };
        }
        window.pass=()=>{ const due=[...moments.values()]; moments.clear(); due.forEach(then=>then()) };
        window.scrolls=false; addEventListener('pointercancel',()=>{window.scrolls=true},true); 0");
    let pressed = format!("document.querySelector({card:?}).hasAttribute('data-pressed')");
    page.js("window.scrollTo(0, 200)");
    let (x, y) = middle(&mut page, card);
    touch(&mut page, "touchStart", Some((x, y)));
    page.wait("window.moments.size===1");
    for step in 1..=6 {
        touch(
            &mut page,
            "touchMove",
            Some((x, y - 25.0 * f64::from(step))),
        );
    }
    page.wait("window.scrolls");
    page.js("window.pass()");
    assert_eq!(page.js(&pressed), false, "while scrolling");
    // Letting go in the middle of the movement would keep the page rolling below the next finger.
    touch(&mut page, "touchCancel", None);

    // A finger that rests presses it, but not before.
    page.js("window.scrollTo(0, 200)");
    page.settle();
    let at = middle(&mut page, card);
    touch(&mut page, "touchStart", Some(at));
    page.wait("window.moments.size===1");
    assert_eq!(page.js(&pressed), false, "before the finger has rested");
    page.js("window.pass()");
    assert_eq!(page.js(&pressed), true, "once it has rested");
    page.wait(&gives_way(card));
    touch(&mut page, "touchCancel", None);
    page.wait(&format!("!({})", gives_way(card)));
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_link_with_a_held_key_belongs_to_the_browser() {
    let mut page = sample(PHONE);
    let (x, y) = middle(&mut page, ".bottom .destination:nth-child(2)");
    // Counts the clicks that the app leaves alone, and keeps Chrome from opening a tab.
    page.js("window.left=[]; addEventListener('click',e=>{left.push(!e.defaultPrevented); e.preventDefault()}); 0");
    for modifiers in [2, 0] {
        for event in ["mousePressed", "mouseReleased"] {
            page.call(
                "Input.dispatchMouseEvent",
                json!({"type":event,"button":"left","clickCount":1,"x":x,"y":y,"modifiers":modifiers}),
            );
        }
        let path = if modifiers == 0 { "/history" } else { "/stats" };
        page.wait(&format!("location.pathname==={path:?}"));
    }
    assert_eq!(page.js("window.left"), json!([true, false]));
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn no_box_flashes_over_a_control_that_is_touched() {
    let mut page = sample(PHONE);
    for control in [
        ".bottom .destination",
        ".entry",
        ".top .home",
        ".search input",
    ] {
        let color = style(&mut page, control, "-webkit-tap-highlight-color");
        assert_eq!(color, "rgba(0, 0, 0, 0)", "{control}");
    }
    // A finger that rests on a button must not mark its name like text either.
    assert_eq!(
        style(&mut page, ".bottom .destination", "user-select"),
        "none"
    );
    assert_ne!(style(&mut page, ".search input", "user-select"), "none");
}

/// Milliseconds until the animation of an element is over.
fn lasts(page: &mut Browser, selector: &str) -> f64 {
    let time = style(page, selector, "animation-duration");
    time.trim_end_matches('s').parse::<f64>().unwrap() * 1000.0
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn pages_and_menus_are_there_quickly() {
    let mut page = sample(PHONE);
    let time = lasts(&mut page, ".page > *");
    assert!(time <= 180.0, "a page takes {time} ms");
    page.click("View");
    page.wait("!!document.querySelector('.popover')");
    let time = lasts(&mut page, ".popover");
    assert!(time <= 320.0, "a sheet takes {time} ms");
    page.click("Close");
    page.click("Open menu");
    page.wait("!!document.querySelector('.menu .dialog')");
    let time = lasts(&mut page, ".menu .dialog");
    assert!(time <= 320.0, "the menu takes {time} ms");
}

/// Whether the app wants to hear about the end of every animation on the page.
fn hears_animations(page: &mut Browser) -> bool {
    let root = page.call(
        "Runtime.evaluate",
        json!({"expression":"document.querySelector('#main')"}),
    );
    let listeners = page.call(
        "DOMDebugger.getEventListeners",
        json!({"objectId":root["result"]["objectId"]}),
    );
    let listeners = listeners["listeners"].as_array().unwrap();
    assert!(listeners.iter().any(|l| l["type"] == "click"));
    listeners.iter().any(|l| l["type"] == "animationend")
}

/// One element that waits for its animation makes the page report all of them. In the installed apps
/// each report stops the page, right when a new one opens.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn animations_are_only_reported_while_something_waits_for_one() {
    let mut page = sample(PHONE);
    page.wait("!document.querySelector('.arriving, .flying')");
    assert!(!hears_animations(&mut page), "after the start");
    page.js("history.pushState(null,'','/sharing')");
    page.reload();
    page.wait(
        "!!document.querySelector('.bottom') && !document.querySelector('.arriving, .flying')",
    );
    assert!(!hears_animations(&mut page), "after the next start");
    page.click("Withdraw");
    page.wait("!!document.querySelector('.toast')");
    page.js("document.querySelector('.toast').getAnimations().forEach(a=>a.finish())");
    page.wait("!document.querySelector('.toast')");
    assert!(!hears_animations(&mut page), "after a message");
}

/// On a slow phone the start is over before the name could take over the A.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_start_without_a_flight_leaves_no_listener_behind() {
    let mut page = sample(PHONE);
    page.call("Page.enable", json!({}));
    // A name without a place on the screen can't take over the A either.
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source":"new MutationObserver((_,o)=>{if(!document.head) return; o.disconnect();
            const style=document.createElement('style'); style.textContent='.wordmark{display:none!important}';
            document.head.append(style)}).observe(document,{childList:true,subtree:true})"}),
    );
    page.reload();
    page.wait("!!document.querySelector('.bottom') && !!document.querySelector('.wordmark') && !document.querySelector('.arriving, .flying')");
    assert!(!hears_animations(&mut page));
}
