//! Opens a page of the real app without a browser and hands back what it shows.

use crate::app::App;
use analytify_platform::{Store, write};
pub use analytify_stage::Node;
use analytify_stage::picture;
use analytify_ui::{Language, Preferences};
use dioxus::{
    core::NoOpMutations,
    history::{History, MemoryHistory},
    prelude::*,
};
use std::{
    future::Future,
    pin::pin,
    rc::Rc,
    task::{Context, Waker},
};

/// Opens a page in German with sample data.
pub fn open(path: &str) -> Node {
    open_with(path, |_| {})
}

pub fn open_with(path: &str, change: impl FnOnce(&mut Preferences)) -> Node {
    let _ = write(Store::Tab, "sample", "1");
    render(path, change)
}

/// Opens a page before anyone signed in.
pub fn open_signed_out(path: &str) -> Node {
    render(path, |_| {})
}

fn render(path: &str, change: impl FnOnce(&mut Preferences)) -> Node {
    let mut prefs = Preferences {
        language: Some(Language::De),
        ..Default::default()
    };
    change(&mut prefs);
    let _ = write(Store::Device, "preferences", &prefs.to_text());
    draw(App, path)
}

/// Draws one part of the app on its own.
pub fn draw_part(part: fn() -> Element) -> Node {
    draw(part, "/")
}

pub fn draw(root: fn() -> Element, path: &str) -> Node {
    let mut dom = VirtualDom::new(root);
    let history: Rc<dyn History> = Rc::new(MemoryHistory::with_initial_path(path));
    dom.provide_root_context(history);
    dom.rebuild_in_place();
    // The sample answers at once, so the page is finished when nothing is left to do.
    let mut context = Context::from_waker(Waker::noop());
    while pin!(dom.wait_for_work()).poll(&mut context).is_ready() {
        dom.render_immediate(&mut NoOpMutations);
    }
    picture(&dom)
}
