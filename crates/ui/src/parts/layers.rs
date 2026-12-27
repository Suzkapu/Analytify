use super::{Choice, Icon, Symbol};
use crate::{use_lang, use_ui};
use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc};

pub(super) type Handle = Signal<Option<Rc<MountedData>>>;

pub(super) fn focus(handle: Handle) {
    if let Some(element) = handle.peek().clone() {
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    }
}

/// The element that takes the focus back after something it opened has closed. The attributes belong on
/// that element. They stay empty until it was opened once, because an element that reports its arrival
/// stops the page of the installed apps for a moment, and a page can have a hundred of them.
pub(super) fn use_way_back(open: bool) -> (Handle, Vec<Attribute>) {
    let mut element: Handle = use_signal(|| None);
    let was_open = use_hook(|| Rc::new(Cell::new(false)));
    was_open.set(was_open.get() || open);
    let report = was_open.get().then(|| {
        dioxus_elements::events::onmounted(move |event: MountedEvent| {
            element.set(Some(event.data()));
        })
    });
    (element, report.into_iter().collect())
}

/// Hears about the end of an animation only while something waits for it. The page has one listener for
/// all animations, so it would otherwise report every single one. In the installed apps each report
/// stops the page. The element has to stay after the end, because only then the listener goes.
pub(super) fn on_animation_end(
    waiting: bool,
    mut then: impl FnMut(String) + 'static,
) -> Vec<Attribute> {
    let end = waiting.then(|| {
        dioxus_elements::events::onanimationend(move |event: Event<AnimationData>| {
            then(event.animation_name())
        })
    });
    end.into_iter().collect()
}

/// Lets Back on a phone close the layer instead of leaving the page.
#[cfg(target_arch = "wasm32")]
fn use_close_request(onclose: EventHandler<()>) {
    use analytify_platform::on_close_request;
    let mut asked = use_signal(|| 0);
    // Every request is good for one time. A layer that stays open needs the next one.
    let mut request = use_hook(|| CopyValue::new(None));
    use_effect(move || {
        if asked() > 0 {
            onclose.call(());
        }
        request.set(Some(on_close_request(move || asked += 1)));
    });
}

/// The Android app hears about Back itself, see `use_back_button` in the client.
#[cfg(not(target_arch = "wasm32"))]
fn use_close_request(_: EventHandler<()>) {}

/// The panel shared by dialogs and popovers. Keeps the keyboard inside while it is open.
#[component]
fn Layer(class: String, title: String, onclose: EventHandler<()>, children: Element) -> Element {
    let l = use_lang();
    let mut panel: Handle = use_signal(|| None);
    use_close_request(onclose);
    rsx! {
        div { class: "backdrop", onclick: move |_| onclose.call(()) }
        // Shift and Tab before the first control must not reach the page behind.
        div { class: "sr", tabindex: "0", onfocus: move |_| focus(panel) }
        section {
            class,
            role: "dialog",
            "aria-modal": "true",
            "aria-label": title.clone(),
            tabindex: "-1",
            onmounted: move |event| {
                panel.set(Some(event.data()));
                focus(panel);
            },
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    event.stop_propagation();
                    // Otherwise the browser would also close the layer below.
                    event.prevent_default();
                    onclose.call(());
                }
            },
            div { class: "layer-head",
                h2 { "{title}" }
                button {
                    class: "icon-button plain",
                    r#type: "button",
                    "aria-label": l.t("Schließen", "Close"),
                    onclick: move |_| onclose.call(()),
                    Symbol { icon: Icon::Close }
                }
            }
            div { class: "layer-body", {children} }
            // Tab past the last control starts again at the top.
            div { tabindex: "0", onfocus: move |_| focus(panel) }
        }
    }
}

/// Whoever opens a dialog is back on the same button after it. An opener that is gone by then
/// changes nothing.
#[cfg(target_arch = "wasm32")]
fn use_return_to_opener() {
    use analytify_platform::focused;
    let before = use_hook(|| Rc::new(Cell::new(Some(focused()))));
    use_drop(move || {
        if let Some(before) = before.take() {
            before.restore();
        }
    });
}

/// In the apps only the page itself knows its elements. This runs before the dialog is drawn.
#[cfg(not(target_arch = "wasm32"))]
fn use_return_to_opener() {
    use_hook(|| {
        document::eval(
            "const opener = document.activeElement;
            const dialogs = () => document.querySelectorAll('.dialog').length;
            const before = dialogs();
            let open = false;
            new MutationObserver((_, page) => {
                if (dialogs() > before) open = true;
                else if (open || dialogs() < before) {
                    page.disconnect();
                    setTimeout(() => {
                        if (document.activeElement === document.body) opener?.focus();
                    });
                }
            }).observe(document.body, { childList: true, subtree: true });",
        );
    });
}

/// Interrupts the current task for a decision or a short form.
#[component]
pub fn Dialog(title: String, onclose: EventHandler<()>, children: Element) -> Element {
    use_return_to_opener();
    rsx! {
        div { class: "overlay",
            Layer { class: "layer dialog", title, onclose, {children} }
        }
    }
}

#[component]
pub fn Confirm(
    title: String,
    text: String,
    action: String,
    onconfirm: EventHandler<()>,
    onclose: EventHandler<()>,
) -> Element {
    let l = use_lang();
    rsx! {
        Dialog { title, onclose,
            p { "{text}" }
            div { class: "actions end",
                button { r#type: "button", onclick: move |_| onclose.call(()),
                    {l.t("Abbrechen", "Cancel")}
                }
                button {
                    class: "primary",
                    r#type: "button",
                    onclick: move |_| {
                        onclose.call(());
                        onconfirm.call(());
                    },
                    "{action}"
                }
            }
        }
    }
}

/// A button with a panel. The panel opens next to the button, or as a sheet on narrow screens.
#[component]
pub fn Popover(
    /// Read aloud, and shown as the heading of the panel.
    title: String,
    icon: Icon,
    /// Visible text on the button. Without it the button only shows the icon.
    text: Option<String>,
    #[props(default)] badge: usize,
    #[props(default)] class: String,
    open: Signal<bool>,
    children: Element,
) -> Element {
    let (trigger, way_back) = use_way_back(open());
    let label = text.is_none().then(|| title.clone());
    rsx! {
        span { class: "anchor {class}",
            button {
                class: if label.is_some() { "icon-button" } else { "" },
                r#type: "button",
                "aria-haspopup": "dialog",
                "aria-expanded": open(),
                "aria-label": label,
                onclick: move |_| open.toggle(),
                ..way_back,
                Symbol { icon }
                if let Some(text) = text {
                    "{text}"
                }
                if badge > 0 {
                    span { class: "badge", "{badge}" }
                }
            }
            if open() {
                Layer {
                    class: "layer popover",
                    title,
                    onclose: move |()| {
                        open.set(false);
                        focus(trigger);
                    },
                    {children}
                }
            }
        }
    }
}

/// A field to pick one of several values. It opens the menu of the app, because the one a system draws
/// for `select` knows neither the colours nor the shapes of the app.
#[component]
pub fn Dropdown<T: Clone + PartialEq + 'static>(
    /// Read aloud together with the value, and shown as the heading of the menu.
    title: String,
    options: Vec<(T, String)>,
    value: T,
    #[props(default)] class: String,
    onchange: EventHandler<T>,
) -> Element {
    let mut open = use_signal(|| false);
    let (trigger, way_back) = use_way_back(open());
    let mut close = move || {
        open.set(false);
        focus(trigger);
    };
    let text = options
        .iter()
        .find(|(option, _)| *option == value)
        .map(|(_, text)| text.clone())
        .unwrap_or_default();
    let label = format!("{title}: {text}");
    rsx! {
        span { class: "anchor {class}",
            button {
                class: "dropdown",
                r#type: "button",
                "aria-haspopup": "dialog",
                "aria-expanded": open(),
                "aria-label": label,
                onclick: move |_| open.toggle(),
                ..way_back,
                span { "{text}" }
                Symbol { icon: Icon::Down }
            }
            if open() {
                Layer { class: "layer popover", title, onclose: move |()| close(),
                    div {
                        for (index, (option, text)) in options.into_iter().enumerate() {
                            Choice {
                                key: "{index}",
                                chosen: option == value,
                                onclick: move |()| {
                                    close();
                                    onchange.call(option.clone());
                                },
                                "{text}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Shows the latest short message. It leaves when its animation ends.
#[component]
pub fn ToastArea() -> Element {
    let mut ui = use_ui();
    let l = ui.language();
    let toast = (ui.toast)();
    let showing = toast.is_some();
    rsx! {
        div {
            class: "toast-area",
            role: "status",
            "aria-live": "polite",
            ..on_animation_end(showing, move |_| ui.toast.set(None)),
            if let Some(toast) = toast {
                div {
                    key: "{toast.text}",
                    class: "toast",
                    Symbol { icon: Icon::Check }
                    span { class: "grow", "{toast.text}" }
                    if let Some(undo) = toast.undo {
                        button {
                            class: "plain accent",
                            r#type: "button",
                            onclick: move |_| {
                                ui.toast.set(None);
                                undo.call(());
                            },
                            {l.t("Rückgängig", "Undo")}
                        }
                    }
                }
            }
        }
    }
}
