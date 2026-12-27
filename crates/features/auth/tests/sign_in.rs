//! The way in, used like a person would: the first screen, the setup and everything that can go wrong.

use analytify_auth::{LoginScreen, Problem, SetupScreen, is_accepted};
use analytify_platform::{Store, read, write};
use analytify_stage::{Page, Shelf, Stage, note};
use dioxus::prelude::*;

const ID: &str = "0123456789abcdef0123456789abcdef";

fn login(connectable: bool, returning: bool, problem: Option<Problem>) -> Element {
    rsx! {
        LoginScreen {
            problem,
            connectable,
            returning,
            onreconnect: |()| note("reconnect"),
            onsample: |()| note("sample"),
        }
    }
}

fn setup(problem: Option<Problem>, draft: &str) -> Element {
    rsx! {
        SetupScreen {
            redirect: "https://example.com/callback",
            draft,
            problem,
            ondraft: |text| note(format!("draft {text}")),
            valid: |text: String| text == ID,
            onconnect: |id| note(format!("connect {id}")),
        }
    }
}

fn open(screen: fn() -> Element) -> Page {
    Stage::new(screen, &Shelf::default()).open()
}

fn agree() {
    write(Store::Device, "agreement", "0.3-draft 2026-05-14T12:00").unwrap();
    assert!(is_accepted(), "the terms have a new version");
}

const CONNECT: &str = "Accept the terms and connect Spotify";
const SAMPLE: &str = "Try it with sample data";

#[test]
fn a_new_person_reaches_the_setup_and_the_sample() {
    let mut page = open(|| login(true, false, None));
    assert!(page.all("*").iter().all(|n| n.get("role") != "alert"));
    page.press(SAMPLE);
    assert_eq!(page.notes(), ["sample"]);
    page.press("Connect Spotify");
    assert_eq!(page.address(), "/setup");
    // Nobody signs in from here without having read the terms.
    assert!(page.notes().is_empty());
}

#[test]
fn a_saved_id_signs_in_at_once_only_with_the_current_terms() {
    let returning = || login(true, true, Some(Problem::Expired));
    let mut page = open(returning);
    page.press("Connect Spotify");
    assert_eq!((page.address().as_str(), page.notes().len()), ("/setup", 0));

    write(Store::Device, "agreement", "0.1 2026-05-14T12:00").unwrap();
    let mut page = open(returning);
    page.press("Connect Spotify");
    assert_eq!(page.address(), "/setup");

    agree();
    let mut page = open(returning);
    page.press("Connect Spotify");
    assert_eq!(
        (page.address().as_str(), page.notes()),
        ("/here", vec!["reconnect".into()])
    );
    page.press("Change connection");
    assert_eq!(page.address(), "/setup");
}

#[test]
fn without_a_music_service_only_the_sample_is_offered() {
    agree();
    let mut page = open(|| login(false, true, None));
    assert!(!page.text().contains("Connect Spotify"));
    page.press(SAMPLE);
    assert_eq!(page.notes(), ["sample"]);
}

#[test]
fn every_problem_is_told_in_its_own_words() {
    use Problem::*;
    #[component]
    fn Told(problem: Problem) -> Element {
        login(true, false, Some(problem))
    }
    fn all() -> Element {
        rsx! {
            for problem in [InvalidId, Storage, Cancelled, Denied, Expired, Offline, Unreadable, Busy, Failed] {
                Told { problem }
            }
        }
    }
    for stage in [
        Stage::new(all, &Shelf::default()),
        Stage::new(all, &Shelf::default()).german(),
    ] {
        let page = stage.open();
        let mut texts = page.texts(".problem");
        assert_eq!(texts.len(), 9);
        texts.sort();
        texts.dedup();
        assert_eq!(texts.len(), 9, "two problems read the same");
        assert!(
            page.all(".problem")
                .iter()
                .all(|p| p.get("role") == "alert")
        );
    }
}

#[test]
fn a_changed_look_stays_only_if_it_is_applied() {
    let mut page = open(|| login(true, false, None));
    let before = page.prefs();
    let change = |page: &mut Page| {
        page.press("Appearance");
        let palettes = page.all(".dialog button");
        let other = palettes
            .iter()
            .position(|b| b.get("aria-pressed") == "false");
        page.press_nth(".dialog button", other.unwrap());
        assert_ne!(page.prefs(), before, "it shows at once");
    };
    change(&mut page);
    page.press("Cancel");
    assert_eq!((page.dialog().as_str(), page.prefs()), ("", before.clone()));
    change(&mut page);
    page.escape();
    assert_eq!(page.prefs(), before);
    change(&mut page);
    page.press("Apply");
    assert_eq!(page.dialog(), "");
    assert_ne!(page.prefs(), before);
}

#[test]
fn a_correct_id_connects_and_remembers_the_terms() {
    let mut page = open(|| setup(None, ""));
    assert!(!is_accepted());
    page.fill("client-id", &format!("  {ID} "));
    // What was typed survives a look at the dashboard or the legal page.
    assert_eq!(page.notes(), [format!("draft {ID}")]);
    page.submit(CONNECT);
    assert_eq!(page.notes(), [format!("connect {ID}")]);
    let saved = read(Store::Device, "agreement").unwrap();
    assert!(saved.ends_with(" 2026-05-14T12:00"), "{saved}");
}

#[test]
fn a_wrong_id_connects_nothing_and_accepts_nothing() {
    let mut page = open(|| setup(None, ""));
    for wrong in ["", "abc", "0123456789abcdef0123456789abcdeg"] {
        page.fill("client-id", wrong);
        assert_eq!(page.field("client-id").get("aria-invalid"), "false");
        page.notes();
        page.submit(CONNECT);
        assert!(page.notes().is_empty(), "{wrong}");
        assert!(!is_accepted());
        let field = page.field("client-id");
        assert_eq!(field.get("aria-invalid"), "true");
        assert_eq!(field.get("aria-describedby"), "client-id-problem");
        assert!(page.one(".problem").text().contains("32 characters"));
        assert_eq!(page.focused(), "client-id");
    }
    // The reproach goes as soon as someone corrects it.
    page.fill("client-id", ID);
    assert!(page.all(".problem").is_empty());
    page.submit(CONNECT);
    assert!(is_accepted());
}

#[test]
fn a_draft_waits_where_it_was_left() {
    let mut page = open(|| setup(None, ID));
    assert_eq!(page.field("client-id").get("initial_value"), ID);
    page.submit(CONNECT);
    assert_eq!(page.notes(), [format!("connect {ID}")]);
}

#[test]
fn a_problem_stands_where_it_belongs() {
    let page = open(|| setup(Some(Problem::InvalidId), "abc"));
    assert_eq!(page.texts(".problem").len(), 1);
    assert_eq!(page.field("client-id").get("aria-invalid"), "true");
    let page = open(|| setup(Some(Problem::Denied), ID));
    assert_eq!(page.texts(".problem").len(), 1);
    assert!(page.one(".problem").text().contains("User Management"));
    assert_eq!(page.field("client-id").get("aria-invalid"), "false");
}

#[test]
fn the_address_can_be_copied_by_hand_if_the_device_refuses() {
    let mut page = open(|| setup(None, ""));
    assert_eq!(
        page.field("Return address").get("value"),
        "https://example.com/callback"
    );
    let help = "Copying did not work.";
    assert!(!page.text().contains(help));
    // Without a device there is no clipboard.
    page.press("Copy");
    assert!(page.text().contains(help));
    assert!(!page.text().contains("Copied"));
}

#[test]
fn the_terms_can_be_read_before_accepting() {
    let mut page = open(|| setup(None, ""));
    page.press_nth("main a", 1);
    assert_eq!(page.address(), "/legal");
    assert!(!is_accepted());
}
