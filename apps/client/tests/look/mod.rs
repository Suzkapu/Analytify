//! The material of bars and controls, measured in Chrome against the design sketches.
use crate::support::Browser;
use serde_json::json;

const PHONE: (u32, u32) = (402, 874);
const DESKTOP: (u32, u32) = (1320, 944);

fn sample((width, height): (u32, u32)) -> Browser {
    let mut page = Browser::open();
    page.resize(width, height);
    page.click("Try it with sample data");
    page.wait("!!document.querySelector('.ranking .entry strong')");
    page
}

fn style(page: &mut Browser, selector: &str, property: &str) -> String {
    let value = page.js(&format!(
        "getComputedStyle(document.querySelector({selector:?})).getPropertyValue({property:?})"
    ));
    value.as_str().unwrap_or_default().to_owned()
}

/// Left, top, width and height.
fn place(page: &mut Browser, selector: &str) -> [f64; 4] {
    let place = page.js(&format!(
        "(r=>[r.x,r.y,r.width,r.height])(document.querySelector({selector:?}).getBoundingClientRect())"
    ));
    serde_json::from_value(place).expect("a place on the screen")
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn phone_bar_is_a_rounded_card_with_a_lit_tab() {
    let mut page = sample(PHONE);
    let [left, top, width, height] = place(&mut page, ".bottom");
    assert!((15.0..=20.0).contains(&left), "starts at {left}");
    assert!(
        (left * 2.0 + width
            - page
                .js("document.documentElement.clientWidth")
                .as_f64()
                .unwrap())
        .abs()
            < 1.0,
        "is centred"
    );
    assert!((62.0..=72.0).contains(&height), "is {height} high");
    assert!(top + height <= 874.0 - 10.0, "floats above the edge");
    let radius = style(&mut page, ".bottom", "border-top-left-radius");
    assert_eq!(radius, "20px");

    let tab = ".bottom [aria-current]";
    let [_, _, tab_width, tab_height] = place(&mut page, tab);
    assert!(tab_width < width / 5.0 - 4.0, "tab is {tab_width} wide");
    assert!(
        tab_height < height - 10.0,
        "tab is {tab_height} of {height}"
    );
    let light = page.js("(s=>[s.backgroundImage.includes('gradient'), Math.round(parseFloat(s.width))])(getComputedStyle(document.querySelector('.bottom'),'::before'))");
    assert_eq!(light, json!([true, tab_width.round() as u32]), "lit tab");

    // The count sits beside its icon.
    let icon = place(&mut page, ".bottom .destination:nth-child(4) .icon");
    let badge = place(&mut page, ".bottom .destination:nth-child(4) .badge");
    assert!(badge[0] >= icon[0] + icon[2], "count covers the icon");
    assert!(badge[1] < icon[1] + icon[3] / 2.0, "count is not raised");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn desktop_tab_is_lit_without_a_ring() {
    let mut page = sample(DESKTOP);
    let light = page.js("(s=>[s.backgroundImage.includes('gradient'), s.boxShadow.includes('0px 0px 0px 1px'), parseFloat(s.left)])(getComputedStyle(document.querySelector('.tabs'),'::before'))");
    assert_eq!(light, json!([true, false, 0]), "on the first tab");
}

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
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn controls_have_a_soft_edge_and_fields_a_strong_one() {
    let mut page = sample(PHONE);
    page.js("location.href='/settings/appearance'");
    page.wait("!!document.querySelector('.swatches button')");
    let roles = page.js(r#"(()=>{
        const app=document.querySelector('.app');
        const add=(tag)=>app.appendChild(document.createElement(tag));
        const button=getComputedStyle(add('button')).borderTopColor;
        const search=add('div'); search.className='search';
        const fields=[add('input'),add('select'),search].map(f=>getComputedStyle(f).borderTopColor);
        const probe=add('i'); probe.style.color='var(--border)';
        const strong=getComputedStyle(probe).color; probe.style.color='var(--edge)';
        return [button, getComputedStyle(probe).color, strong, ...fields];
    })()"#);
    assert_eq!(roles[0], roles[1], "button edge");
    for (field, name) in ["input", "select", "search"].iter().enumerate() {
        assert_eq!(roles[field + 3], roles[2], "edge of {name}");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn round_buttons_look_small_and_stay_easy_to_hit() {
    let mut page = sample(PHONE);
    for button in [".top-end .icon-button", ".page-head .icon-button"] {
        let [_, _, width, height] = place(&mut page, button);
        assert_eq!([width, height], [44.0, 44.0], "{button}");
        assert_eq!(style(&mut page, button, "border-top-width"), "3px");
        assert_eq!(style(&mut page, button, "background-clip"), "padding-box");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_logo_stays_crisp() {
    let mut page = Browser::open();
    assert_eq!(style(&mut page, ".login-card .wordmark", "filter"), "none");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn navigation_is_readable_over_every_cover() {
    use analytify_ui::{Background, Palette};
    let mut page = sample(PHONE);
    for (palette, background) in [
        (Palette::Spotify, Background::Dark),
        (Palette::Iris, Background::Light),
        (Palette::Ember, Background::Ash),
        (Palette::Ocean, Background::Onyx),
    ] {
        let prefs = json!({"palette":palette,"background":background,"less_motion":true});
        page.js(&format!(
            "localStorage.setItem('analytify.preferences',JSON.stringify({prefs}))"
        ));
        page.js("history.replaceState(null,'','/playlists')");
        page.reload();
        page.wait("!!document.querySelector('.tiles .cover')");
        // The brightest and the darkest thing a cover can be.
        for cover in ["#fff", "#000", "#ffe600"] {
            page.js(&format!("document.querySelectorAll('.tiles .item').forEach(e=>{{e.style.background={cover:?};e.querySelector('.cover').style.visibility='hidden'}})"));
            eprintln!("{palette:?} {background:?} over {cover}");
            for n in 1..=5 {
                page.contrast_in_place(&format!(
                    ".bottom .destination:nth-child({n}) span:not(.badge)"
                ));
            }
        }
    }
}

/// Records a value on every frame until it is read.
fn record(page: &mut Browser, value: &str) {
    page.js(&format!(
        "window.seen=[]; (function next(){{window.seen.push({value}); requestAnimationFrame(next)}})()"
    ));
}

fn seen(page: &mut Browser) -> Vec<f64> {
    let seen = page.js("window.seen");
    serde_json::from_value(seen).expect("numbers")
}

const LENS: &str =
    "(s=>parseFloat(s.width))(getComputedStyle(document.querySelector('.bottom'),'::before'))";

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_highlight_stretches_on_its_way_to_the_next_tab() {
    let mut page = sample(PHONE);
    record(&mut page, LENS);
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let widths = seen(&mut page);
    let (first, last) = (widths[0], *widths.last().unwrap());
    let widest = widths.iter().copied().fold(0.0, f64::max);
    assert!(first > 40.0 && (first - last).abs() < 1.0, "{first} {last}");
    assert!(widest > first * 1.3, "stays {widest} wide");
}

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
    // The browser itself only reacts after the finger has rested or left, which feels slow.
    page.js(
        "window.waited=new Promise(done=>addEventListener('pointerdown',e=>{
        const target=e.target.closest('a,button'), from=performance.now();
        (function look(){
            const scale=getComputedStyle(target).scale;
            if(scale!=='none' && scale!=='1') done(performance.now()-from);
            else if(performance.now()-from>1000) done(1000);
            else requestAnimationFrame(look);
        })();
    },{capture:true,once:true})); 0",
    );
    let tab = ".bottom .destination:nth-child(2)";
    let at = middle(&mut page, tab);
    touch(&mut page, "touchStart", Some(at));
    let waited = page.js("window.waited").as_f64().unwrap();
    assert!(waited < 90.0, "the tab gave way after {waited} ms");
    assert_eq!(page.js("location.pathname"), "/stats", "before it opens");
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
    page.js("window.scrollTo(0, 200)");
    let (x, y) = middle(&mut page, card);
    page.js(&format!(
        "window.pressed=false; new MutationObserver(()=>{{window.pressed=true}}).observe(document.querySelector({card:?}),{{attributes:true}})"
    ));
    touch(&mut page, "touchStart", Some((x, y)));
    for step in 1..=6 {
        touch(
            &mut page,
            "touchMove",
            Some((x, y - 25.0 * f64::from(step))),
        );
    }
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(page.js("window.pressed"), false, "while scrolling");
    touch(&mut page, "touchEnd", None);

    // A finger that rests presses it.
    page.js("window.scrollTo(0, 200)");
    page.settle();
    let at = middle(&mut page, card);
    touch(&mut page, "touchStart", Some(at));
    page.wait(&gives_way(card));
    touch(&mut page, "touchCancel", None);
    page.wait(&format!("!({})", gives_way(card)));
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

const NEAR: &str = "new DOMMatrix(getComputedStyle(document.querySelector('.dots .near')).translate.replace(/^(\\S+).*/,'translate($1)')).e";

#[test]
#[ignore = "requires Chrome and a release web build"]
fn dots_rush_with_the_page_and_stand_still_with_less_motion() {
    let mut page = sample(PHONE);
    let stats = page.js(NEAR).as_f64().unwrap();
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    page.wait(&format!("Math.abs({NEAR} - {stats}) > 600"));
    assert!(page.js(NEAR).as_f64().unwrap() < stats, "to the left");
    // Every moving part costs the graphics a surface of its own. Dozens overload a weak phone.
    page.js("window.parts=new Set()");
    page.click("History");
    page.expect_page("/history", "Listening history");
    page.js("document.getAnimations().map(a=>a.effect.target).filter(e=>e.closest('.dots')).forEach(e=>parts.add(e))");
    let parts = page.js("parts.size").as_u64().unwrap();
    assert!((3..=4).contains(&parts), "{parts} parts of the dots move");
    // At rest the dots move one pixel at a time, so that most frames need no drawing.
    let drift = style(&mut page, ".dots .near", "animation-timing-function");
    assert!(drift.starts_with("steps("), "{drift}");

    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({less_motion:true}))");
    page.reload();
    page.wait("!!document.querySelector('.dots .near')");
    let before = page.js(NEAR);
    page.click("Stats");
    page.expect_page("/stats", "Stats");
    assert_eq!(page.js(NEAR), before);
    let moving = page.js("document.getAnimations().filter(a=>a.playState==='running').length");
    assert_eq!(moving, 0);
}

/// Puts a dot behind the middle of an element and returns how much it changes the picture there.
#[test]
#[ignore = "requires Chrome and a release web build"]
fn dots_shine_through_cards_and_lists() {
    for density in ["Normal", "Compact"] {
        let mut page = Browser::open();
        page.resize(PHONE.0, PHONE.1);
        page.js(&format!("localStorage.setItem('analytify.preferences',JSON.stringify({{less_motion:true,density:{density:?}}}))"));
        page.reload();
        page.click("Try it with sample data");
        page.wait("!!document.querySelector('.ranking .entry strong')");
        // An empty spot right below the title of the second place.
        page.js(r#"(()=>{
            const card=document.querySelectorAll('.ranking .item')[1];
            card.scrollIntoView({block:'center'});
            card.querySelectorAll('.entry *').forEach(e=>e.style.visibility='hidden');
            const r=card.querySelector('.entry').getBoundingClientRect();
            const dot=document.querySelector('.dots .near i');
            window.spot=[r.x+r.width/2, r.y+r.height/2];
            document.querySelectorAll('.dots i').forEach(e=>{e.style.visibility='hidden'});
            const layer=dot.parentElement.getBoundingClientRect();
            dot.style.cssText=`left:${spot[0]-layer.x-20}px;top:${spot[1]-layer.y-20}px;width:40px;height:40px;opacity:.9`;
        })()"#);
        let with = page.pixel("window.spot");
        page.js("document.querySelector('.dots').style.visibility='hidden'; document.querySelectorAll('.dots i').forEach(e=>{e.style.visibility='hidden'})");
        let without = page.pixel("window.spot");
        let change: f64 = with.iter().zip(without).map(|(a, b)| (a - b).abs()).sum();
        assert!(change > 25.0, "{density}: {with:?} and {without:?}");
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn main_text_is_readable_even_with_a_dot_behind_it() {
    let mut page = sample(PHONE);
    page.js("document.querySelectorAll('.dots i').forEach(e=>e.style.visibility='hidden');
        document.querySelector('.dots').style.background='var(--accent)';
        document.querySelector('.dots').style.opacity=getComputedStyle(document.querySelector('.dots .near i')).opacity");
    page.contrast(".ranking .item:nth-child(2) .entry strong");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn one_choice_in_a_menu_ends_with_a_check() {
    let mut page = sample(PHONE);
    page.click("Playlists");
    page.click("Custom");
    page.wait("document.querySelectorAll('.choice-row').length===5");
    let marks = page.js("[...document.querySelectorAll('.choice-row')].map(e=>[e.ariaPressed, e.lastElementChild.matches('.icon')])");
    assert_eq!(
        marks,
        json!([
            ["true", true],
            ["false", false],
            ["false", false],
            ["false", false],
            ["false", false]
        ])
    );
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn bars_stay_clear_of_the_system_bars_of_a_phone() {
    let mut page = sample(PHONE);
    let logo = "header.top svg";
    let [_, logo_before, ..] = place(&mut page, logo);
    let [_, bar_before, ..] = place(&mut page, ".bottom");
    page.call(
        "Emulation.setSafeAreaInsetsOverride",
        json!({"insets": {"top": 40, "bottom": 24}}),
    );
    let [_, logo_after, ..] = place(&mut page, logo);
    let [_, bar_after, ..] = place(&mut page, ".bottom");
    assert_eq!(logo_after - logo_before, 40.0, "the logo moves down");
    assert_eq!(bar_before - bar_after, 24.0, "the bar moves up");

    page.offline(true);
    page.wait("!!document.querySelector('.offline')");
    let words = page.js(
        "(r=>{r.selectNodeContents(document.querySelector('.offline'));return r.getBoundingClientRect().top})(document.createRange())",
    );
    let words = words.as_f64().unwrap();
    assert!(words >= 40.0, "the offline note starts at {words}");
}

/// Marks every page from now on like an installed app does. Returns what ends that again.
fn as_installed(page: &mut Browser) -> serde_json::Value {
    let mark = "new MutationObserver((_,o)=>{document.documentElement.classList.add('installed');o.disconnect()}).observe(document,{childList:true})";
    page.call("Page.enable", json!({}));
    let script = page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({ "source": mark }),
    );
    json!({ "identifier": script["identifier"] })
}

/// Opens the page like an installed app does and returns whether the strike covers the finished page,
/// first at once and then after it had the time to end.
fn strike(page: &mut Browser, installed: bool) -> [bool; 2] {
    let mark = installed.then(|| as_installed(page));
    // Slowly, so that the page is ready long before the strike ends.
    page.call("Animation.enable", json!({}));
    page.call("Animation.setPlaybackRate", json!({ "playbackRate": 0.05 }));
    page.js("window.before = true");
    page.visit("/");
    page.wait("!window.before && !!document.querySelector('.login-card')");
    // On the website only the A is left, on its way over a page that already works.
    let shown = "(s=>s.display!=='none'&&s.visibility==='visible'&&s.opacity>.9&&!/, 0(\\.\\d+)?\\)$/.test(s.backgroundColor))(getComputedStyle(document.querySelector('#splash')))";
    let gone = "(s=>s.display==='none'||s.visibility==='hidden')(getComputedStyle(document.querySelector('#splash')))";
    let first = page.js(shown) == json!(true);
    if first {
        let [_, _, width, height] = place(page, "#splash .mark");
        assert!(width > 100.0 && height == width, "{width} by {height}");
    }
    page.js("Promise.all(document.querySelector('#splash').getAnimations({subtree:true}).map(a=>a.finish()))");
    page.wait(gone);
    let last = page.js(shown) == json!(true);
    if let Some(mark) = mark {
        page.call("Page.removeScriptToEvaluateOnNewDocument", mark);
    }
    [first, last]
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_strike_of_an_installed_app_ends_before_the_page_shows() {
    let mut page = Browser::start(16);
    assert_eq!(strike(&mut page, true), [true, false], "in an app");
    assert_eq!(strike(&mut page, false), [false, false], "on the website");

    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({less_motion:true}))");
    assert_eq!(strike(&mut page, true), [false, false], "with less motion");
    page.js("localStorage.clear()");
    page.call(
        "Emulation.setEmulatedMedia",
        json!({"features":[{"name":"prefers-reduced-motion","value":"reduce"}]}),
    );
    assert_eq!(
        strike(&mut page, true),
        [false, false],
        "when the system asks"
    );
}

/// Opens the page and returns the colours of its first picture, before the app is there: the page, the
/// logo, the browser's own bars, and how many parts of the logo move.
fn first_picture(page: &mut Browser) -> serde_json::Value {
    page.call("Page.enable", json!({}));
    let script = page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({ "source": "new MutationObserver((_,o)=>{
            const splash=document.querySelector('#splash');
            if(!splash?.querySelector('.mark path')) return;
            o.disconnect();
            const color=(e)=>getComputedStyle(e);
            window.first=[color(document.documentElement).backgroundColor,color(splash).color,
                document.querySelector('meta[name=theme-color]').content,
                splash.getAnimations({subtree:true}).length>0,
                document.querySelector('#main').childElementCount];
        }).observe(document,{childList:true,subtree:true})" }),
    );
    page.js("window.before = true");
    page.visit("/");
    page.wait("!window.before && !!document.querySelector('.login-card')");
    page.call(
        "Page.removeScriptToEvaluateOnNewDocument",
        json!({ "identifier": script["identifier"] }),
    );
    page.js("window.first")
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_start_already_has_the_chosen_colours() {
    let mut page = Browser::start(28);
    let dark = json!(["rgb(28, 28, 28)", "rgb(30, 215, 96)", "#1c1c1c", true, 0]);
    assert_eq!(first_picture(&mut page), dark, "on a new device");

    // The app keeps the colours for the next start as soon as they are chosen.
    let choose = |page: &mut Browser, prefs: serde_json::Value| {
        page.js(&format!(
            "localStorage.setItem('analytify.preferences',JSON.stringify({prefs}))"
        ));
        first_picture(page);
        page.wait("!!localStorage.getItem('analytify.start')");
        first_picture(page)
    };
    let light = choose(&mut page, json!({"background":"Light"}));
    assert_eq!(light[0], "rgb(244, 244, 242)");
    assert_eq!(light[2], "#f4f4f2");
    assert_ne!(light[1], dark[1], "the logo stays readable");
    assert_eq!([&light[3], &light[4]], [&json!(true), &json!(0)]);

    let still = choose(&mut page, json!({"palette":"Iris","less_motion":true}));
    assert_eq!(
        still,
        json!(["rgb(28, 28, 28)", "rgb(204, 173, 255)", "#1c1c1c", false, 0])
    );

    // With "follow the system" the page itself finds out what the system uses.
    let follow = json!({"follow_system":true,"day_background":"Light","night_background":"Onyx"});
    choose(&mut page, follow);
    for (scheme, expected) in [("light", "rgb(244, 244, 242)"), ("dark", "rgb(0, 0, 0)")] {
        page.call(
            "Emulation.setEmulatedMedia",
            json!({"features":[{"name":"prefers-color-scheme","value":scheme}]}),
        );
        assert_eq!(first_picture(&mut page)[0], expected, "{scheme}");
    }
}

/// The middle and the width of an A: of the one that flies, or of the one in the name.
const A: &str = "((all)=>{const r=all.map(e=>e.getBoundingClientRect()),
    left=Math.min(...r.map(r=>r.left)),right=Math.max(...r.map(r=>r.right)),
    top=Math.min(...r.map(r=>r.top)),bottom=Math.max(...r.map(r=>r.bottom));
    return [(left+right)/2,(top+bottom)/2,right-left]})";

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_a_of_the_start_flies_into_the_name() {
    let mut page = Browser::open();
    let shown = "(s=>s.display!=='none'&&s.visibility==='visible')(getComputedStyle(document.querySelector('#splash')))";
    let hidden =
        "getComputedStyle(document.querySelector('.wordmark path')).opacity==='0'".to_string();
    page.call("Page.enable", json!({}));
    page.call("Animation.enable", json!({}));
    for (width, path) in [(390, "/"), (1280, "/"), (390, "/stats"), (1280, "/stats")] {
        page.resize(width, 844);
        // Phones draw their scroll bar over the page.
        page.call(
            "Emulation.setScrollbarsHidden",
            json!({ "hidden": width == 390 }),
        );
        page.js("sessionStorage.clear()");
        if path == "/stats" {
            page.js("void sessionStorage.setItem('analytify.sample','1')");
        }
        // Slowly, so that the flight is still on when the test looks.
        page.call("Animation.setPlaybackRate", json!({ "playbackRate": 0.01 }));
        page.js("window.before = true");
        page.visit(path);
        page.wait("!window.before && !!document.querySelector('.flying')");
        let at = format!("{path} at {width}");
        assert_eq!(page.js(shown), json!(true), "{at}");
        assert_eq!(page.js(&hidden), json!(true), "only one A, {at}");
        let covers = "!!document.elementFromPoint(innerWidth/2,innerHeight/2).closest('#splash')";
        assert_eq!(page.js(covers), json!(false), "it stops no click, {at}");

        // To the last moment of the flight.
        page.js(
            "document.querySelector('#splash .mark').getAnimations().forEach(a=>{a.pause();a.currentTime=499.99})",
        );
        let flying = page.js(&format!(
            "{A}([...document.querySelectorAll('#splash .mark > g:first-child path')])"
        ));
        let name = page.js(&format!(
            "{A}([1,6].map(n=>document.querySelector(`.wordmark path:nth-child(${{n}})`)))"
        ));
        for part in 0..3 {
            let [flying, name] = [&flying, &name].map(|a| a[part].as_f64().unwrap());
            assert!((flying - name).abs() < 1.0, "{flying} for {name}, {at}");
        }

        page.js("document.getAnimations().forEach(a=>{try{a.finish()}catch{}})");
        page.wait("!document.querySelector('.flying, .arriving')");
        assert_eq!(page.js(shown), json!(false), "{at}");
        assert_eq!(page.js(&hidden), json!(false), "{at}");
        // A name on a later page simply shows.
        page.call("Animation.setPlaybackRate", json!({ "playbackRate": 1 }));
        if path == "/" {
            page.click("Try it with sample data");
            page.wait("!!document.querySelector('.home .wordmark')");
            assert_eq!(
                page.js("!!document.querySelector('.home .flying, .home .arriving')"),
                json!(false)
            );
        }
    }

    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({less_motion:true}))");
    page.js("window.before = true");
    page.visit("/stats");
    page.wait("!window.before && !!document.querySelector('.wordmark')");
    assert_eq!(page.js(shown), json!(false), "with less motion");
    assert_eq!(page.js(&hidden), json!(false), "with less motion");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_cover_of_a_playlist_has_one_size() {
    let mut page = Browser::open();
    page.click("Try it with sample data");
    for (width, height) in [PHONE, (1320, 944)] {
        page.resize(width, height);
        for name in ["Night Drive", "Favourite tracks"] {
            page.click("Playlists");
            page.click(name);
            page.wait("!!document.querySelector('.playlist-head > .cover')");
            let size = "document.querySelector('.playlist-head > .cover').offsetWidth";
            assert_eq!(page.js(size), json!(88), "{name} at {width}");
        }
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn two_buttons_of_a_toolbar_share_a_line_on_a_phone() {
    let mut page = Browser::open();
    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({language:'De'}))");
    page.js("sessionStorage.setItem('analytify.sample','1')");
    // Chrome keeps some of that for its scrollbar, unlike a phone.
    page.resize(PHONE.0, PHONE.1);
    for (path, buttons) in [
        ("/playlists", "Playlists|Eigene"),
        ("/playlists/night", "Hinzugefügt|Wie in der Playlist"),
    ] {
        page.visit(path);
        page.wait("document.querySelectorAll('.toolbar button').length > 1");
        // Chrome for Linux brings this font along. It is as wide as Arial and wider than Roboto.
        // The system font of a computer that runs the tests may be wider than that of any phone.
        page.js("document.querySelector('.app').style.fontFamily = 'Liberation Sans'");
        let lines = format!(
            "(names=>{{const at=names.map(n=>[...document.querySelectorAll('.toolbar button')].find(b=>b.innerText.trim().endsWith(n))?.getBoundingClientRect().top);return at[0]>0&&at[0]===at[1]}})({}.split('|'))",
            json!(buttons)
        );
        page.wait(&lines);
    }
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_start_of_an_installed_app_never_comes_back() {
    let mut page = Browser::open();
    as_installed(&mut page);
    page.js("window.before = true");
    page.visit("/");
    page.wait("!window.before && !!document.querySelector('.flying')");
    page.wait("!document.querySelector('.flying')");
    let covered = "(s=>s.display!=='none'&&s.visibility==='visible')(getComputedStyle(document.querySelector('#splash')))";
    assert_eq!(page.js(covered), json!(false), "after the flight");
    // The name that took over the A leaves with the login page.
    page.js("[...document.querySelectorAll('.login-card button')].find(b=>b.innerText==='Try it with sample data').click()");
    page.wait("!!document.querySelector('.home .wordmark')");
    assert_eq!(page.js(covered), json!(false), "on the next page");

    // The same when that happens in the middle of the flight.
    page.js("sessionStorage.clear()");
    page.call("Animation.enable", json!({}));
    page.call("Animation.setPlaybackRate", json!({ "playbackRate": 0.01 }));
    page.js("window.before = true");
    page.visit("/");
    page.wait("!window.before && !!document.querySelector('.flying')");
    page.js("[...document.querySelectorAll('.login-card button')].find(b=>b.innerText==='Try it with sample data').click()");
    page.wait("!!document.querySelector('.home .wordmark')");
    assert_eq!(page.js(covered), json!(false), "during the flight");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn cards_on_a_phone_are_small_with_room_around_them() {
    let mut page = sample(PHONE);
    // Phones draw their scroll bar over the page.
    page.call("Emulation.setScrollbarsHidden", json!({"hidden":true}));
    let tile = ".tiles .item:not(.first)";
    let air = "(all=>all[1].x-all[0].x-all[0].width)([...document.querySelectorAll('.tiles .item:not(.first)')].map(e=>e.getBoundingClientRect()))";
    let covers = "[...document.querySelectorAll('.tiles .cover')].every(e=>Math.abs(e.offsetWidth-e.offsetHeight)<=1)";
    for (path, ready) in [
        ("/stats", ".ranking .entry strong"),
        ("/history", ".tiles.plays .entry"),
        ("/playlists", ".tiles .entry"),
        ("/league", ".recommendations .tiles .entry"),
    ] {
        // Two cards still share a line on a narrow phone.
        for width in [360, PHONE.0] {
            page.resize(width, PHONE.1);
            page.visit(path);
            page.wait(&format!(
                "location.pathname==={path:?} && !!document.querySelector({ready:?})"
            ));
            let [left, _, wide, _] = place(&mut page, tile);
            assert!(left >= 20.0, "{path} at {width} starts at {left}");
            assert!(
                (120.0..=171.0).contains(&wide),
                "{path} at {width} is {wide} wide"
            );
            let air = page.js(air).as_f64().unwrap();
            assert!(air >= 20.0, "{path} at {width} has {air} between cards");
            assert_eq!(page.js(covers), true, "{path} at {width} cuts a cover");
        }
    }
    for (path, card, most) in [
        ("/stats", ".tiles .item.first", 100.0),
        ("/settings", ".setting-tile", 100.0),
        ("/compare", ".source", 100.0),
    ] {
        page.visit(path);
        page.wait(&format!(
            "location.pathname==={path:?} && !!document.querySelector({card:?})"
        ));
        let [_, _, _, high] = place(&mut page, card);
        assert!(high <= most, "{card} is {high} high");
    }

    // A computer has the room already.
    page.resize(DESKTOP.0, DESKTOP.1);
    page.visit("/stats");
    page.wait("location.pathname==='/stats' && !!document.querySelector('.ranking .entry strong')");
    assert_eq!(style(&mut page, ".tiles", "column-gap"), "16px");
    assert_eq!(style(&mut page, tile, "font-size"), "16px");
}

/// How many cards share the first full line below the first place.
const IN_A_ROW: &str = "(all=>all.filter(r=>Math.abs(r.top-all[0].top)<1).length)([...document.querySelectorAll('.tiles .item:not(.first)')].map(e=>e.getBoundingClientRect()))";

#[test]
#[ignore = "requires Chrome and a release web build"]
fn a_phone_shows_as_many_cards_in_a_row_as_chosen() {
    let mut page = sample(PHONE);
    // Phones draw their scroll bar over the page.
    page.call("Emulation.setScrollbarsHidden", json!({"hidden":true}));
    for (choice, count) in [("Two", 2), ("Three", 3), ("Four", 4), ("Five", 5)] {
        page.js(&format!(
            "localStorage.setItem('analytify.preferences',JSON.stringify({{per_row:{choice:?}}}))"
        ));
        for (path, ready) in [
            ("/stats", ".ranking .entry strong"),
            ("/history", ".tiles.plays .entry"),
            ("/playlists", ".tiles .entry"),
            ("/playlists/night", ".tiles.contents .entry"),
        ] {
            for width in [360, PHONE.0] {
                page.resize(width, PHONE.1);
                page.js("window.before = true");
                page.visit(path);
                page.wait(&format!(
                    "!window.before && !!document.querySelector({ready:?})"
                ));
                let at = format!("{path} at {width} with {count}");
                assert_eq!(page.js(IN_A_ROW), count, "{at}");
                assert_eq!(
                    page.js("document.documentElement.scrollWidth"),
                    width,
                    "{at}"
                );
                let small = page.js("[...document.querySelectorAll('.tiles .item > .entry')].filter(e=>e.offsetWidth<44||e.offsetHeight<44).length");
                assert_eq!(small, 0, "too small to hit, {at}");
                let covers = page.js("[...document.querySelectorAll('.tiles .cover')].every(e=>Math.abs(e.offsetWidth-e.offsetHeight)<=1)");
                assert_eq!(covers, true, "cuts a cover, {at}");
            }
        }
    }

    // Cards inside a panel follow the choice too.
    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({per_row:'Three'}))");
    for path in ["/friends", "/league"] {
        page.js("window.before = true");
        page.visit(path);
        page.wait("!window.before && !!document.querySelector('.tiles .entry')");
        assert_eq!(page.js(IN_A_ROW), 3, "{path}");
    }

    // With large text fewer cards fit, so that their names stay readable.
    page.js("localStorage.setItem('analytify.preferences',JSON.stringify({per_row:'Five',text_size:'Larger'}))");
    page.js("window.before = true");
    page.visit("/stats");
    page.wait("!window.before && !!document.querySelector('.ranking .entry strong')");
    let fit = page.js(IN_A_ROW).as_u64().unwrap();
    assert!((2..5).contains(&fit), "{fit} cards with large text");

    // A computer has its own number.
    page.resize(DESKTOP.0, DESKTOP.1);
    let fit = page.js(IN_A_ROW).as_u64().unwrap();
    assert!(fit > 5, "{fit} cards on a computer");
}

#[test]
#[ignore = "requires Chrome and a release web build"]
fn the_view_menu_changes_cards_in_a_row_and_the_first_place() {
    let mut page = sample(PHONE);
    assert_eq!(page.js(IN_A_ROW), 2);
    page.click("View");
    page.click("3");
    page.wait(&format!("{IN_A_ROW}===3"));
    page.click("Highlight first place");
    page.wait("!document.querySelector('.ranking .first')");
    page.wait(&format!("{IN_A_ROW}===3"));
    // Rows have no cards beside each other.
    page.click("Compact");
    page.wait("![...document.querySelectorAll('.popover [role=group]')].some(g=>g.ariaLabel.startsWith('Cards'))");
    page.click("Normal");
    page.click("Close");
    page.reload();
    page.wait("!!document.querySelector('.ranking .entry strong')");
    page.wait(&format!("{IN_A_ROW}===3"));
    assert_eq!(
        page.js("!!document.querySelector('.ranking .first')"),
        false
    );
    // The choice belongs to Stats alone.
    page.click("Playlists");
    page.expect_page("/playlists", "Playlists");
    assert_eq!(page.js(IN_A_ROW), 2);
}
