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

/// A full disk ends the whole transaction later, a value that cannot be saved is refused at once.
/// Filling a real disk depends on what Chrome remembers about it, so the failure is made here.
#[test]
#[ignore = "requires Chrome and the storage example for the web"]
fn saved_data_survives_a_reload_and_a_failed_change() {
    for failure in ["this.transaction.abort()", "throw new Error('refused')"] {
        let mut page = open();
        let source = format!(
            "const put = IDBObjectStore.prototype.put;
            IDBObjectStore.prototype.put = function (value, key) {{
                const request = put.call(this, value, key);
                if (key === 'full') {failure};
                return request;
            }};"
        );
        page.call("Page.enable", json!({}));
        page.call(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({"source":source}),
        );
        assert_eq!(step(&mut page, "show"), "done");
        assert_eq!(step(&mut page, "save"), "done a=one b=two");
        assert_eq!(step(&mut page, "refused"), "done a=one b=two");
        assert_eq!(step(&mut page, "show"), "done a=one b=two");
    }
}

#[test]
#[ignore = "requires Chrome and the storage example for the web"]
fn a_deleted_database_starts_again_empty() {
    let mut page = open();
    step(&mut page, "save");
    assert_eq!(step(&mut page, "deleted"), "done a=new");
    assert_eq!(step(&mut page, "show"), "done a=new");
}

/// One tab reads what is there, another one saves, and then the first one deletes.
#[test]
#[ignore = "requires Chrome and the storage example for the web"]
fn two_tabs_wait_for_each_other() {
    assert_eq!(step(&mut open(), "titles"), "done kept");
}

#[test]
#[ignore = "requires Chrome and the storage example for the web"]
fn nobody_waits_for_someone_who_left() {
    assert_eq!(step(&mut open(), "waiting"), "done free");
}
