//! What is saved in a real browser. The steps are in `crates/storage/examples/browser.rs`.
use crate::support::{Browser, site};
use serde_json::json;

fn open() -> Browser {
    Browser::start_with(16, site::serve("browser/debug"))
}

/// Loads the page again for every step, so nothing survives outside of the database.
fn step(page: &mut Browser, name: &str) -> String {
    page.visit(&format!("/?{name}"));
    page.wait(&format!(
        "location.search==='?{name}' && /^(done|failed)/.test(document.title)"
    ));
    page.js("document.title").as_str().unwrap().into()
}

#[test]
#[ignore = "requires Chrome and the storage example for the web"]
fn the_browser_keeps_data_like_every_other_place() {
    assert_eq!(step(&mut open(), "contract"), "done passed");
}

#[test]
#[ignore = "requires Chrome and the storage example for the web"]
fn saved_data_survives_a_reload_and_a_full_disk() {
    let mut page = open();
    // Chrome remembers for a while how much space is left, so the limit comes first.
    let origin = page.site.origin.clone();
    page.call(
        "Storage.overrideQuotaForOrigin",
        json!({"origin":origin,"quotaSize":5_000_000}),
    );
    assert_eq!(step(&mut page, "show"), "done");
    assert_eq!(step(&mut page, "save"), "done a=one b=two");
    assert_eq!(step(&mut page, "show"), "done a=one b=two");
    assert_eq!(step(&mut page, "fill"), "done a=one b=two");
    assert_eq!(step(&mut page, "show"), "done a=one b=two");
}

#[test]
#[ignore = "requires Chrome and the storage example for the web"]
fn a_deleted_database_starts_again_empty() {
    let mut page = open();
    step(&mut page, "save");
    assert_eq!(step(&mut page, "deleted"), "done a=new");
    assert_eq!(step(&mut page, "show"), "done a=new");
}
