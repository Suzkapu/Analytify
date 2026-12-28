//! Administration: what is refused must stay as it was, and every change is written down.

mod around;

use analytify_core::{Capabilities, Date, Moment};
use analytify_settings::{AdminState, Job, JobState, Report};
use analytify_stage::{Page, Shelf, Stage, note};
use around::settings;
use dioxus::prelude::*;

fn job(name: &str, state: JobState) -> Job {
    Job {
        name: name.into(),
        state,
        last_success: Moment::new(Date::new(2026, 5, 12), 3, 0),
    }
}

fn report(about: &str) -> Report {
    Report {
        about: about.into(),
        text: format!("Something about {about}"),
        decision: None,
    }
}

fn screen(category: &str) -> Element {
    let state = AdminState::provide();
    use_hook(|| {
        let jobs = vec![
            job("Rankings", JobState::Done),
            job("Plays", JobState::Failed),
            job("Genres", JobState::Stopped),
        ];
        state.load(jobs, vec![report("Frida"), report("Nora")]);
    });
    use_effect(move || note(format!("leagues {}", (state.leagues_open)())));
    rsx! {
        {settings(category, "")}
        button {
            onclick: move |_| state.report("Lena".into(), "A new one".into()),
            "Someone reports"
        }
        button { onclick: move |_| state.load(vec![], vec![report("Mika")]), "Another source" }
    }
}

fn open() -> Page {
    Stage::new(|| screen("admin"), &Shelf::default()).open()
}

/// The rows of a list on the page, with everything they say.
fn row(page: &Page, about: &str) -> String {
    let rows = page.texts(".collection .item").into_iter();
    let rows: Vec<_> = rows.filter(|row| row.starts_with(about)).collect();
    assert_eq!(rows.len(), 1, "{about}");
    rows.concat()
}

fn activity(page: &Page) -> Vec<String> {
    page.texts("ul.tight li")
}

#[test]
fn administration_exists_only_with_the_role() {
    let links = |page: &Page| page.texts("a").iter().any(|a| a.contains("Admin settings"));
    assert!(links(&Stage::new(|| screen(""), &Shelf::default()).open()));
    let shelf = Shelf::default().that_can(Capabilities::default());
    assert!(!links(&Stage::new(|| screen(""), &shelf).open()));
    // The address alone leads to the overview, without a word about the service.
    let page = Stage::new(|| screen("admin"), &shelf).open();
    assert_eq!(page.one("h1").text(), "Settings");
    assert!(!page.text().contains("Service health") && !links(&page));
}

#[test]
fn only_a_failed_job_can_run_again() {
    let mut page = open();
    assert!(row(&page, "Plays").contains("Failed · last success"));
    // One button: a running job needs none, and a stopped one belongs to its owner.
    assert!(row(&page, "Genres").contains("can’t be retried"));
    page.press("Retry");
    let plays = row(&page, "Plays");
    assert!(plays.contains("Running") && plays.contains("14"), "{plays}");
    assert!(plays.contains("12:24"), "{plays}");
    assert!(!page.can_press("Retry"));
    assert_eq!(activity(&page), ["Retried: Plays succeeded"]);
}

#[test]
fn limits_and_switches_are_written_down_with_the_latest_first() {
    let mut page = open();
    assert!(page.text().contains("No changes yet."));
    assert_eq!(page.notes(), ["leagues true"]);
    page.press("6 hours");
    let pressed = page.all("button").into_iter();
    let pressed: Vec<_> = pressed
        .filter(|b| b.get("aria-pressed") == "true")
        .collect();
    assert_eq!(
        pressed.iter().map(|b| b.text()).collect::<Vec<_>>(),
        ["6 hours"]
    );
    let switch = |page: &mut Page| page.press_nth("button.switch-row", 0);
    switch(&mut page);
    assert_eq!(page.notes(), ["leagues false"]);
    switch(&mut page);
    assert_eq!(page.notes(), ["leagues true"]);
    let expected = [
        "New leagues allowed succeeded",
        "New leagues paused succeeded",
        "Interval changed: 6 h succeeded",
    ];
    assert_eq!(activity(&page), expected);
    assert!(!page.text().contains("No changes yet."));
}

#[test]
fn an_announcement_shows_before_it_is_published() {
    let mut page = open();
    assert!(!page.can_press("Publish"));
    assert!(page.all(".notice").is_empty());
    page.fill("Announcement", "Back at noon");
    let preview = page.one(".notice").text();
    assert!(preview.contains("Preview") && preview.contains("Back at noon"));
    assert!(activity(&page).is_empty());
    page.press("Publish");
    assert_eq!(activity(&page), ["Announcement changed succeeded"]);
    // The same text twice is no change, but taking it back is one.
    assert!(!page.can_press("Publish"));
    page.fill("Announcement", "  ");
    assert!(page.all(".notice").is_empty() && page.can_press("Publish"));
}

#[test]
fn a_decision_needs_a_reason() {
    let mut page = open();
    page.press_nth(".collection button", 2);
    assert_eq!(page.dialog(), "Nora");
    assert!(page.one(".dialog").text().contains("Something about Nora"));
    assert!(!page.can_press("Decide"));
    page.fill("Reason", "   ");
    assert!(!page.can_press("Decide"));
    page.press("Warning");
    page.fill("Reason", " Be kind ");
    page.press("Decide");
    assert_eq!(page.dialog(), "");
    // Only this report is decided, and nobody can decide it a second time.
    assert!(row(&page, "Nora").ends_with("Warning: Be kind"));
    assert!(row(&page, "Frida").ends_with("Review"));
    assert_eq!(activity(&page), ["Report decided: Nora succeeded"]);
}

#[test]
fn a_dialog_that_is_closed_decides_nothing() {
    let mut page = open();
    page.press_nth(".collection button", 1);
    page.fill("Reason", "Never mind");
    page.escape();
    assert_eq!(page.dialog(), "");
    assert!(row(&page, "Frida").ends_with("Review"));
    assert!(activity(&page).is_empty());
    // The next one starts empty.
    page.press_nth(".collection button", 1);
    assert!(!page.can_press("Decide"));
    page.fill("Reason", "Fine");
    page.press("Decide");
    assert!(row(&page, "Frida").ends_with("No action: Fine"));
}

#[test]
fn a_new_report_arrives_and_another_source_leaves_nothing_behind() {
    let mut page = open();
    page.press("Someone reports");
    assert!(row(&page, "Lena").contains("A new one") && row(&page, "Lena").ends_with("Review"));
    page.press("6 hours");
    page.press_nth("button.switch-row", 0);
    page.notes();
    page.press("Another source");
    assert_eq!(page.texts(".collection .item").len(), 1);
    assert!(row(&page, "Mika").ends_with("Review"));
    assert!(activity(&page).is_empty());
    assert_eq!(page.notes(), ["leagues true"]);
}
