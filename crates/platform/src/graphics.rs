//! Lets the Linux app draw with the graphics card.
//!
//! Three things kept it from that on Wayland. Dioxus turns the way through the graphics card off for
//! everyone. The WebKitGTK of Ubuntu, which is also in the AppImage, turns it off for NVIDIA. And the
//! driver of NVIDIA announces its pictures in a way that GTK 3 can't answer, which ends the app. Without
//! the graphics card, the whole page is painted again for every step of scrolling, and glass has no blur.
//!
//! A computer where this goes wrong must not lose the app. A start leaves a mark until the page has
//! shown. After two starts that never got there, this version draws without the graphics card.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// The mark of a start that has not shown a page yet: the version and the number of such starts.
const MARK: &str = "graphics-start";

/// How many starts in a row may fail. A single one can also be a computer that was switched off.
const TRIES: u32 = 2;

/// Whether this start draws with the graphics card. Only then its page says anything about the card.
static ON_CARD: AtomicBool = AtomicBool::new(false);

/// Whether to draw with the graphics card. `None` leaves everything as the libraries want it.
fn choose(wayland: bool, switch: Option<&str>, failed: u32) -> Option<bool> {
    if !wayland {
        return None;
    }
    match switch {
        // The switch of WebKitGTK itself. It is what people find when they look for help.
        Some("0") => Some(true),
        Some(switch) if !switch.is_empty() => Some(false),
        _ => Some(failed < TRIES),
    }
}

/// How many starts of this version never showed a page.
fn failed(mark: &str, version: &str) -> u32 {
    match mark.split_once(' ') {
        Some((marked, count)) if marked == version => count.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

fn mark() -> Option<PathBuf> {
    Some(super::folder()?.join(MARK))
}

/// Chooses how this start draws. Has to come first of all in `main`, before anything else runs beside
/// it. Says whether the app draws with the graphics card, which Dioxus must then not turn off.
pub fn prepare() -> bool {
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    let named = |name| std::env::var(name).ok();
    let wayland = named("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
        || named("XDG_SESSION_TYPE").is_some_and(|kind| kind == "wayland");
    let mark = mark();
    let failed = mark
        .as_ref()
        .and_then(|mark| std::fs::read_to_string(mark).ok())
        .map_or(0, |mark| failed(&mark, VERSION));
    let switch = named("WEBKIT_DISABLE_DMABUF_RENDERER");
    if choose(wayland, switch.as_deref(), failed) != Some(true) {
        return false;
    }
    if let Some(mark) = mark {
        let _ = mark.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(mark, format!("{VERSION} {}", failed + 1));
    }
    // Both mean nothing to other drivers and to a WebKitGTK that is not from Ubuntu. The second one lets
    // the driver of NVIDIA announce pictures in the old way.
    set("WEBKIT_FORCE_DMABUF_RENDERER", "1");
    set("__NV_DISABLE_EXPLICIT_SYNC", "1");
    ON_CARD.store(true, Ordering::Relaxed);
    true
}

/// The page has shown. If the graphics card drew it, that works here. The mark of earlier failures stays
/// after a start without the card, otherwise the next one would fail again.
pub fn works() {
    if !ON_CARD.load(Ordering::Relaxed) {
        return;
    }
    if let Some(mark) = mark() {
        let _ = std::fs::remove_file(mark);
    }
}

#[allow(unsafe_code)]
fn set(name: &str, value: &str) {
    // SAFETY: `prepare` runs at the start of `main`, while there is only this one thread.
    unsafe { std::env::set_var(name, value) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wayland_draws_with_the_graphics_card() {
        assert_eq!(choose(true, None, 0), Some(true));
    }

    #[test]
    fn one_start_that_was_cut_short_changes_nothing() {
        assert_eq!(choose(true, None, 1), Some(true));
    }

    #[test]
    fn two_failed_starts_draw_without_the_graphics_card() {
        assert_eq!(choose(true, None, 2), Some(false));
    }

    #[test]
    fn a_person_can_turn_it_off_or_insist_on_it() {
        assert_eq!(choose(true, Some("1"), 0), Some(false));
        assert_eq!(choose(true, Some("0"), 2), Some(true));
        assert_eq!(choose(true, Some(""), 0), Some(true));
    }

    #[test]
    fn x11_stays_as_it_was() {
        assert_eq!(choose(false, None, 0), None);
        assert_eq!(choose(false, Some("1"), 0), None);
    }

    #[test]
    fn a_new_version_tries_again() {
        assert_eq!(failed("0.0.440 2", "0.0.440"), 2);
        assert_eq!(failed("0.0.440 2", "0.0.441"), 0);
        assert_eq!(failed("", "0.0.440"), 0);
        assert_eq!(failed("0.0.440 many", "0.0.440"), 0);
    }
}
