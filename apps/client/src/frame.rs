//! The window of the Linux app has no title bar. Its buttons are part of the app and its edges are
//! drawn here. `native.rs` connects them with the real window.

use analytify_ui::{Icon, Symbol, use_lang};
use dioxus::prelude::*;

/// What someone wants from the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wish {
    Minimise,
    /// Fill the screen, or go back to the size before.
    Maximise,
    Close,
    /// Follow the pointer until its button is let go.
    Move,
    Resize(Edge),
}

/// A side or corner of the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    North,
    East,
    South,
    West,
    NorthEast,
    SouthEast,
    SouthWest,
    NorthWest,
}

impl Edge {
    // The corners come last, so that they lie above the sides.
    const ALL: [Self; 8] = [
        Self::North,
        Self::East,
        Self::South,
        Self::West,
        Self::NorthEast,
        Self::SouthEast,
        Self::SouthWest,
        Self::NorthWest,
    ];

    /// The short name, which is also the one of the pointer in CSS.
    fn name(self) -> &'static str {
        match self {
            Self::North => "n",
            Self::East => "e",
            Self::South => "s",
            Self::West => "w",
            Self::NorthEast => "ne",
            Self::SouthEast => "se",
            Self::SouthWest => "sw",
            Self::NorthWest => "nw",
        }
    }
}

impl Wish {
    /// Reads what `WATCH` reports.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "move" => Some(Self::Move),
            "maximise" => Some(Self::Maximise),
            edge => Edge::ALL
                .into_iter()
                .find(|e| e.name() == edge)
                .map(Self::Resize),
        }
    }
}

/// Reports when someone pulls at an edge, moves the window at the bar of the app or at the top of a
/// page, or clicks there twice. The page decides that by itself, because every event that the app
/// listens to would stop the page for a moment. A click alone must not move the window, otherwise the
/// second one never arrives.
pub const WATCH: &str = "
let from = null;
const free = (event) => {
    const at = event.target;
    if (event.button !== 0 || !at.closest) return false;
    if (at.closest('a, button, input, select, textarea, label, p, h1, h2, h3, [tabindex]')) return false;
    return at.closest('.top') || event.clientY < 48;
};
window.addEventListener('mousedown', (event) => {
    from = null;
    const edge = event.button === 0 && event.target.dataset?.window;
    if (edge) {
        event.preventDefault();
        dioxus.send(edge);
    } else if (free(event)) {
        event.preventDefault();
        if (event.detail === 2) dioxus.send('maximise');
        else from = event;
    }
}, true);
window.addEventListener('mousemove', (event) => {
    if (!from || Math.hypot(event.screenX - from.screenX, event.screenY - from.screenY) < 4) return;
    if (event.buttons & 1) dioxus.send('move');
    from = null;
}, true);
window.addEventListener('mouseup', () => { from = null; }, true);
await new Promise(() => {});";

/// The window around the app. Missing where the system draws the title bar, and on the website.
#[derive(Clone, Copy)]
pub struct Frame {
    pub maximised: Signal<bool>,
    wish: Callback<Wish>,
}

impl Frame {
    pub fn provide(wish: impl FnMut(Wish) + 'static) -> Self {
        provide_context(Self {
            maximised: Signal::new(false),
            wish: Callback::new(wish),
        })
    }
}

/// Minimise, maximise and close, in the order that Linux and Windows use.
#[component]
pub fn WindowButtons() -> Element {
    let l = use_lang();
    let Some(Frame { maximised, wish }) = try_use_context::<Frame>() else {
        return rsx! {};
    };
    let (size, icon) = if maximised() {
        (l.t("Verkleinern", "Restore size"), Icon::Restore)
    } else {
        (l.t("Maximieren", "Maximise"), Icon::Maximise)
    };
    let buttons = [
        (
            Wish::Minimise,
            l.t("Minimieren", "Minimise"),
            Icon::Minimise,
        ),
        (Wish::Maximise, size, icon),
        (Wish::Close, l.t("Schließen", "Close"), Icon::Close),
    ];
    rsx! {
        div { class: "window-buttons", role: "group", "aria-label": l.t("Fenster", "Window"),
            for (does , name , icon) in buttons {
                button {
                    key: "{does:?}",
                    r#type: "button",
                    "aria-label": name,
                    title: name,
                    onclick: move |_| wish.call(does),
                    Symbol { icon }
                }
            }
        }
    }
}

/// The buttons for a page that has no bar.
#[component]
pub fn WindowCorner() -> Element {
    if try_use_context::<Frame>().is_none() {
        return rsx! {};
    }
    rsx! {
        div { class: "window-corner", WindowButtons {} }
    }
}

/// A thin line around the window. Pulling at it changes the size.
#[component]
pub fn WindowEdges() -> Element {
    let Some(frame) = try_use_context::<Frame>() else {
        return rsx! {};
    };
    if (frame.maximised)() {
        return rsx! {};
    }
    rsx! {
        div { class: "window-edges", "aria-hidden": "true",
            for edge in Edge::ALL {
                i { key: "{edge.name()}", "data-window": edge.name() }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_can_ask_for_every_edge() {
        for edge in Edge::ALL {
            assert_eq!(Wish::parse(edge.name()), Some(Wish::Resize(edge)));
        }
    }

    #[test]
    fn the_page_can_move_and_maximise_but_nothing_else() {
        assert_eq!(Wish::parse("move"), Some(Wish::Move));
        assert_eq!(Wish::parse("maximise"), Some(Wish::Maximise));
        assert_eq!(Wish::parse("close"), None);
        assert_eq!(Wish::parse(""), None);
    }
}
