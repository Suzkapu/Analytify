//! The stage has to refuse what a person could not do, or a test would pass on a broken screen.

use analytify_core::{
    Capabilities, Date, Moment, MusicSource, Obstacle, Pending, Period, SourceError,
};
use analytify_stage::{
    Key, Page, Shelf, Stage, artist, everything, note, open_app, play, playlist, ranking, song,
};
use analytify_ui::{Confirm, LoadState, SaveCopy, SearchField, use_load, use_ui};
use dioxus::{history::History, prelude::*};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn controls() -> Element {
    let mut on = use_signal(|| false);
    let mut text = use_signal(String::new);
    let mut asking = use_signal(|| false);
    rsx! {
        button { onclick: move |_| on.toggle(), if on() { "On" } else { "Off" } }
        button { disabled: true, onclick: move |_| note("never"), "Locked" }
        button { onclick: move |_| note("twin"), "Twin" }
        button { "aria-label": "Second", onclick: move |_| note("second"), "Twin" }
        button { "Deaf" }
        SearchField { label: "Search", value: text(), oninput: move |t| text.set(t) }
        form { onsubmit: move |event| {
                event.prevent_default();
                note(format!("sent {text}"));
            },
            button { r#type: "submit", disabled: text.read().is_empty(), "Send" }
        }
        button { onclick: move |_| asking.set(true), "Ask" }
        analytify_ui::Link { to: "/elsewhere", "Leave" }
        if asking() {
            Confirm {
                title: "Sure?",
                text: "",
                action: "Yes",
                onclose: move |()| asking.set(false),
                onconfirm: move |()| use_ui().say("Done"),
            }
        }
    }
}

fn open() -> Page {
    Stage::new(controls, &Shelf::default()).open()
}

fn refuses(act: impl FnOnce(&mut Page)) -> bool {
    let mut page = open();
    let refused = catch_unwind(AssertUnwindSafe(|| act(&mut page))).is_err();
    assert!(page.notes().is_empty(), "it happened all the same");
    refused
}

#[test]
fn pressing_a_button_changes_the_page() {
    let mut page = open();
    page.press("Off");
    assert_eq!(page.texts("button")[0], "On");
    page.press("On");
    assert_eq!(page.texts("button")[0], "Off");
    page.press("Second");
    page.press_nth("button", 2);
    assert_eq!(page.notes(), ["second", "twin"]);
    assert!(page.notes().is_empty());
}

#[test]
fn what_a_person_could_not_do_fails_the_test() {
    assert!(refuses(|page| page.press("Locked")));
    assert!(refuses(|page| page.press("Missing")));
    assert!(refuses(|page| page.press("Deaf")));
    assert!(refuses(|page| page.press_nth("button", 1)));
    assert!(refuses(|page| page.press_nth("button", 4)));
    assert!(refuses(|page| page.press_nth("button", 40)));
    assert!(refuses(|page| page.submit("Send")));
    assert!(refuses(|page| page.submit("Off")));
    assert!(refuses(|page| page.fill("Missing", "x")));
    assert!(refuses(|page| page.choose("Missing")));
    assert!(refuses(Page::escape));
    // A selector that nobody understands must not look like an element that is not there.
    for selector in ["#send", "a > b", "a, b", "[role]"] {
        assert!(
            refuses(|page| assert!(page.all(selector).is_empty())),
            "{selector}"
        );
    }
    let page = open();
    assert!(page.can_press("Off"));
    assert!(!page.can_press("Locked"));
    assert!(!page.can_press("Missing"));
}

#[test]
fn a_filled_field_can_be_sent() {
    let mut page = open();
    page.fill("Search", "abc");
    page.submit("Send");
    assert_eq!(page.notes(), ["sent abc"]);
}

#[test]
fn a_dialog_takes_the_focus_and_closes_with_escape() {
    let mut page = open();
    assert_eq!(page.dialog(), "");
    page.press("Ask");
    assert_eq!(
        (page.dialog(), page.focused()),
        ("Sure?".into(), "Sure?".into())
    );
    page.escape();
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), String::new())
    );
    page.press("Ask");
    page.press("Yes");
    assert_eq!(
        (page.dialog(), page.message()),
        (String::new(), "Done".into())
    );
}

#[test]
fn a_link_changes_the_address_and_keeps_the_screen() {
    let mut page = open();
    page.press("Off");
    page.press("Leave");
    assert_eq!(page.address(), "/elsewhere");
    assert_eq!(page.texts("button")[0], "On");
}

#[test]
fn a_page_that_was_replaced_is_not_on_the_way_back() {
    #[component]
    fn App() -> Element {
        let history = dioxus::history::history();
        let (replacing, pushing) = (history.clone(), history);
        rsx! {
            button { onclick: move |_| replacing.replace("/instead".into()), "Instead" }
            button { onclick: move |_| pushing.push("/next".into()), "Next" }
        }
    }
    let mut page = open_app(App, "/first");
    assert!(!page.can_go_back());
    page.press("Instead");
    assert_eq!(page.address(), "/instead");
    assert!(!page.can_go_back());
    page.press("Next");
    assert!(page.can_go_back());
}

#[test]
fn the_way_forward_opens_after_going_back() {
    #[component]
    fn App() -> Element {
        let history = dioxus::history::history();
        let (on, back) = (history.clone(), history);
        let mut seen = use_signal(String::new);
        let mut look = move |on: &dyn History| {
            seen.set(format!("{} {}", on.current_route(), on.can_go_forward()));
        };
        rsx! {
            button {
                onclick: move |_| {
                    back.push("/next".into());
                    back.go_back();
                    look(&*back);
                },
                "There and back"
            }
            button {
                onclick: move |_| {
                    on.go_forward();
                    look(&*on);
                },
                "Forward"
            }
            p { "{seen}" }
        }
    }
    let mut page = open_app(App, "/first");
    page.press("There and back");
    assert_eq!(page.one("p").text(), "/first true");
    page.press("Forward");
    assert_eq!(page.one("p").text(), "/next false");
}

#[test]
fn the_browser_can_go_back_without_asking_the_page() {
    let mut page = open();
    page.press("Leave");
    page.browser_back();
    assert_eq!(page.address(), "/here");
    assert!(!page.can_go_back());

    #[derive(Clone, PartialEq, Routable)]
    enum Places {
        #[route("/:name")]
        Place { name: String },
    }
    #[component]
    fn Place(name: String) -> Element {
        rsx! {
            p { "{name}" }
            Link { to: "/second", "Next" }
        }
    }
    let mut page = open_app(|| rsx! { Router::<Places> {} }, "/first");
    page.press("Next");
    assert_eq!(page.one("p").text(), "second");
    page.browser_back();
    assert_eq!(page.one("p").text(), "first");
    page.browser_forward();
    assert_eq!(page.one("p").text(), "second");
}

#[test]
#[should_panic(expected = "nothing to go forward to")]
fn the_browser_cannot_go_forward_from_the_last_page() {
    open().browser_forward();
}

#[test]
#[should_panic(expected = "nothing to go back to")]
fn the_browser_cannot_go_back_from_the_first_page() {
    open().browser_back();
}

fn library() -> Element {
    let songs = use_load(|| (), |source, ()| source.playlist_songs("one"));
    let count = songs.data.read().as_ref().map(Vec::len);
    let tracks: Vec<_> = songs
        .data
        .read()
        .iter()
        .flatten()
        .map(|s| s.track.clone())
        .collect();
    rsx! {
        LoadState { of: songs }
        SaveCopy { name: "Copy", count: tracks.len(), songs: move |()| tracks.clone() }
        if let Some(count) = count {
            p { "{count} here" }
        }
    }
}

#[test]
fn the_shelf_can_be_slow_and_broken() {
    let shelf = Shelf::default().with(playlist("One"), &[song("a", &["Mira"])]);
    shelf.is_slow(true);
    let mut page = Stage::new(library, &shelf).open();
    assert!(page.all("p").iter().all(|p| p.text() != "1 here"));
    shelf.is_slow(false);
    page.settle();
    assert!(page.texts("p").contains(&"1 here".to_string()));
    assert_eq!(shelf.asked(), ["one"]);

    shelf.fails(SourceError::Failed);
    let mut page = Stage::new(library, &shelf).open();
    assert!(!page.texts("p").contains(&"1 here".to_string()));
    shelf.asked();
    shelf.fails(None);
    page.press("Try again");
    assert!(page.texts("p").contains(&"1 here".to_string()));
    assert_eq!(shelf.asked(), ["refresh", "one"]);

    shelf.keeps_closed("one", SourceError::Denied);
    let page = Stage::new(library, &shelf).open();
    assert!(!page.texts("p").contains(&"1 here".to_string()));
}

#[test]
fn the_shelf_remembers_every_copy() {
    let shelf = Shelf::default().with(playlist("One"), &[song("a", &[]), song("b", &[])]);
    let mut page = Stage::new(library, &shelf).open();
    page.press("Save a copy");
    page.fill("Name of the new playlist", "Mine");
    page.submit("Save");
    assert_eq!(
        shelf.copies(),
        [("Mine".into(), vec!["a".into(), "b".into()])]
    );
}

#[test]
fn a_page_can_be_german() {
    let page = Stage::new(library, &Shelf::default().with(playlist("One"), &[]))
        .german()
        .open();
    assert_eq!(page.texts("button"), ["Kopie speichern"]);
}

#[test]
#[should_panic(expected = "never comes to rest")]
fn a_page_that_draws_itself_forever_fails() {
    fn screen() -> Element {
        let mut count = use_signal(|| 0);
        use_effect(move || {
            let now = count();
            count.set(now + 1);
        });
        rsx! { "{count}" }
    }
    Stage::new(screen, &Shelf::default()).open();
}

#[test]
fn a_picture_shows_what_a_browser_would_receive() {
    fn screen() -> Element {
        let (whole, part) = (3, 1.5);
        rsx! {
            p { class: "first", class: if whole > 2 { "second" }, id: "old", "data-whole": whole, "data-part": part,
                b { "Deep" }
            }
            input { value: "a" }
            i { onclick: |_| (), "Loud" }
            i { "Quiet" }
        }
    }
    let page = Stage::new(screen, &Shelf::default()).open();
    let first = page.one("p.first.second");
    assert_eq!(first.get("data-whole"), "3");
    assert_eq!(first.get("data-part"), "1.5");
    assert_eq!(
        (page.listeners("i", "onclick"), page.all("i").len()),
        (1, 2)
    );
    assert_eq!(page.listeners("p", "onclick"), 0);
    assert!(page.place("p") < page.place("b") && page.place("b") < page.place("input"));
}

#[test]
fn a_press_also_reaches_what_is_around_it() {
    fn screen() -> Element {
        rsx! {
            div { onclick: |_| note("around"), onmounted: |_| note("arrived"),
                button { onclick: |_| note("button"), onmounted: |_| (), "Press" }
            }
        }
    }
    let mut page = Stage::new(screen, &Shelf::default()).open();
    // Only its own arrival, not the one of the button.
    assert_eq!(page.notes(), ["arrived"]);
    page.press_in("button", "Press");
    assert_eq!(page.notes(), ["button", "around"]);
}

#[test]
fn preferences_and_limits_reach_the_page() {
    fn screen() -> Element {
        let can = use_ui().source.read().capabilities();
        rsx! { "{can:?}" }
    }
    let page = Stage::new(screen, &Shelf::default())
        .prefers(|prefs| prefs.highlight_first = !prefs.highlight_first)
        .open();
    let usual = Stage::new(screen, &Shelf::default()).open().prefs();
    assert_ne!(page.prefs().highlight_first, usual.highlight_first);
    assert_eq!(page.text(), format!("{:?}", everything()));
    // The only thing that stays off is saving, which every source decides for itself.
    let rules = format!("{:?}", everything().storage);
    assert!(!page.text().replace(&rules, "").contains("false"));
    let nothing = Shelf::default().that_can(Capabilities::default());
    let page = Stage::new(screen, &nothing).open();
    assert_eq!(page.text(), format!("{:?}", Capabilities::default()));
}

#[test]
fn a_page_hears_what_happens_outside() {
    fn screen() -> Element {
        let mut count = use_context_provider(|| Signal::new(0));
        use_hook(|| COUNT.set(Some(count)));
        rsx! {
            button { onclick: move |_| count += 1, "Pressed {count} times" }
        }
    }
    thread_local! {
        static COUNT: std::cell::Cell<Option<Signal<i32>>> = const { std::cell::Cell::new(None) };
    }
    let mut page = Stage::new(screen, &Shelf::default()).open();
    page.meanwhile(|| COUNT.get().unwrap().set(5));
    assert_eq!(page.texts("button"), ["Pressed 5 times"]);
}

#[test]
fn a_whole_app_brings_its_own_addresses() {
    #[component]
    fn App() -> Element {
        rsx! {
            p { {dioxus::history::history().current_route()} }
        }
    }
    let page = open_app(App, "/there?open=1");
    assert_eq!(page.texts("p"), ["/there?open=1"]);
    assert_eq!(page.address(), "/there?open=1");
}

#[test]
fn the_shelf_has_rankings_and_plays_of_single_days() {
    let day = |day| Date::new(2026, 5, day);
    let shelf = Shelf::default()
        .with_songs(ranking(day(14), vec![song("b", &["Mira"])]))
        .with_songs(ranking(day(7), vec![song("a", &["Mira"])]))
        .with_artists(ranking(day(14), vec![artist("Mira", Some(&["folk"]))]))
        .with_plays(vec![play(
            &song("a", &["Mira"]),
            Moment::new(day(13), 9, 0),
        )]);
    let (four, six) = (Period::FourWeeks, Period::SixMonths);
    // Oldest first, and each day once.
    assert_eq!(shelf.ranking_dates(four), [day(7), day(14)]);
    assert!(shelf.ranking_dates(six).is_empty());
    let songs = wait(shelf.top_songs(four, day(7))).unwrap();
    assert_eq!((songs.period, songs.captured.date), (four, day(7)));
    assert_eq!(songs.entries[0].id, "a");
    let artists = wait(shelf.top_artists(four, day(14))).unwrap();
    assert_eq!(artists.entries[0].genres, Some(vec!["folk".into()]));
    assert_eq!(wait(shelf.plays()).unwrap().plays[0].track.id, "a");
    let missing = Some(SourceError::Unsupported);
    assert_eq!(wait(shelf.top_songs(six, day(7))).err(), missing);
    assert_eq!(wait(shelf.top_songs(four, day(8))).err(), missing);
    assert_eq!(wait(shelf.top_artists(four, day(7))).err(), missing);
    let asked = shelf.asked();
    assert_eq!(
        asked[..3],
        ["songs 2026-05-07", "artists 2026-05-14", "plays"]
    );
    shelf.fails(SourceError::Offline);
    assert_eq!(wait(shelf.plays()).err(), Some(SourceError::Offline));
    let empty = Shelf::default();
    assert_eq!(wait(empty.plays()).err(), missing);
}

fn wait<T>(answer: Pending<T>) -> Result<T, SourceError> {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(answer).poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("a shelf that is not slow answers at once"),
    }
}

/// Everything that happens on a page without anybody pressing something.
fn happenings() -> Element {
    rsx! {
        a { onclick: |event| {
            let plain = event.modifiers().is_empty();
            note(format!("{plain} {:?}", event.trigger_button()))
        }, href: "https://music.example", "Way" }
        section {
            "aria-label": "Part",
            onanimationend: |event| note(event.animation_name()),
            onvisible: |event| note(format!("seen {:?}", event.is_intersecting().ok())),
            onfocus: |_| note("focus"),
            onkeydown: |event| note(event.key().to_string()),
            onmounted: |event| async move {
                let place = event.get_client_rect().await.ok();
                note(format!("{:?}", place.map(|p| [p.min_x(), p.min_y(), p.width(), p.height()])));
            },
        }
        img { onerror: |_| note("broken") }
    }
}

#[test]
fn a_page_hears_what_nobody_presses() {
    let mut page = Stage::new(happenings, &Shelf::default()).open();
    assert_eq!(page.notes(), ["None"]);
    page.press("Way");
    page.press_with_control("Way");
    page.press_with_the_wheel("Way");
    let main = "true Some(Primary)";
    let expected = [main, "false Some(Primary)", "true Some(Auxiliary)"];
    assert_eq!(page.notes(), expected);
    page.animation_ends("section", "fade");
    page.comes_into_view("section");
    page.leaves_the_view("section");
    page.tab_to("section");
    assert_eq!(page.focused(), "Part");
    page.press_key("section", Key::Escape);
    page.picture_breaks("img");
    assert_eq!(
        page.notes(),
        [
            "fade",
            "seen Some(true)",
            "seen Some(false)",
            "focus",
            "Escape",
            "broken"
        ]
    );
}

#[test]
fn an_element_has_a_place_if_the_test_says_so() {
    let page = Stage::new(happenings, &Shelf::default()).placed([1.0, 2.0, 30.0, 4.0]);
    assert_eq!(page.open().notes(), ["Some([1.0, 2.0, 30.0, 4.0])"]);
}

#[test]
fn nothing_happens_where_nobody_listens() {
    let refuses = |act: fn(&mut Page)| {
        let mut page = Stage::new(happenings, &Shelf::default()).open();
        page.notes();
        let refused = catch_unwind(AssertUnwindSafe(|| act(&mut page))).is_err();
        assert!(page.notes().is_empty(), "it happened all the same");
        refused
    };
    assert!(refuses(|page| page.animation_ends("img", "fade")));
    assert!(refuses(|page| page.comes_into_view("img")));
    assert!(refuses(|page| page.tab_to("img")));
    assert!(refuses(|page| page.press_key("img", Key::Escape)));
    assert!(refuses(|page| page.picture_breaks("section")));
    assert!(refuses(|page| page.picture_breaks("video")));
}

#[test]
fn a_copy_can_be_held_back_and_interrupted() {
    let shelf = Shelf::default().holds_back("b", Obstacle::Podcast);
    let (a, b) = (song("a", &[]), song("b", &[]));
    assert_eq!(
        (shelf.obstacle(&a), shelf.obstacle(&b)),
        (None, Some(Obstacle::Podcast))
    );
    let made = wait(shelf.create_playlist("Mine")).unwrap();
    assert_eq!(made.url.as_deref(), Some("https://music.example/Mine"));
    assert_eq!(
        wait(shelf.add_to_playlist(&made.id, std::slice::from_ref(&a))),
        Ok(())
    );
    shelf.fails(SourceError::Failed);
    let failed = Err(SourceError::Failed);
    assert_eq!(wait(shelf.add_to_playlist(&made.id, &[a])), failed);
    shelf.fails(None);
    // What failed did not arrive.
    assert_eq!(wait(shelf.playlist_length(&made.id)), Ok(1));
    let other = wait(shelf.create_playlist("Other")).unwrap();
    assert_eq!(wait(shelf.playlist_length(&other.id)), Ok(0));
}

#[test]
fn an_element_that_was_replaced_has_another_number() {
    fn screen() -> Element {
        let mut version = use_signal(|| 0);
        let mut text = use_signal(|| 0);
        rsx! {
            for version in [version()] {
                p { key: "{version}", title: "{text}" }
            }
            b { "Fixed" }
            button { onclick: move |_| text += 1, "Change" }
            button { onclick: move |_| version += 1, "Replace" }
        }
    }
    let mut page = Stage::new(screen, &Shelf::default()).open();
    let first = page.one("p").number();
    assert!(first.is_some());
    assert_eq!(page.one("b").number(), None);
    page.press("Change");
    assert_eq!(
        (page.one("p").get("title"), page.one("p").number()),
        ("1", first)
    );
    page.press("Replace");
    assert_ne!(page.one("p").number(), first);
}

#[test]
fn a_page_that_the_browser_would_load_anew_fails_the_test() {
    fn screen() -> Element {
        rsx! {
            a { href: "/next", onclick: |_| (), "Careless" }
            a { href: "/next", onclick: |event| event.prevent_default(), "Careful" }
            a { href: "https://music.example", onclick: |_| (), "Away" }
            button { onclick: |_| (), "Button" }
            form { onsubmit: |_| (), button { r#type: "submit", "Send" } }
        }
    }
    let fails = |act: fn(&mut Page)| {
        let mut page = Stage::new(screen, &Shelf::default()).open();
        catch_unwind(AssertUnwindSafe(|| act(&mut page))).is_err()
    };
    assert!(fails(|page| page.press("Careless")));
    assert!(fails(|page| page.submit("Send")));
    assert!(!fails(|page| page.press("Careful")));
    assert!(!fails(|page| page.press("Away")));
    // The other way round, the browser has to open the new tab.
    assert!(!fails(|page| page.press_with_control("Careless")));
    assert!(fails(|page| page.press_with_control("Careful")));
    assert!(fails(|page| page.press_with_the_wheel("Button")));
}

#[test]
fn slow_answers_can_arrive_one_after_another() {
    let shelf = Shelf::default().with(playlist("One"), &[]);
    shelf.is_slow(true);
    let look = |answer: &mut Pending<usize>| {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        answer.as_mut().poll(&mut context).is_ready()
    };
    let copy = shelf.create_playlist("Mine");
    let mut first = shelf.playlist_length("0");
    assert!(!look(&mut first));
    shelf.lets_through();
    let mut second = shelf.playlist_length("0");
    assert!(look(&mut first) && !look(&mut second));
    assert_eq!(wait(copy).unwrap().id, "0");
    shelf.is_slow(false);
    assert!(look(&mut second));
}
