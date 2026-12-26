use super::{Icon, Symbol};
use crate::{use_lang, use_ui};
use dioxus::prelude::*;
use std::rc::Rc;

type Handle = Signal<Option<Rc<MountedData>>>;

fn focus(handle: Handle) {
    if let Some(element) = handle.peek().clone() {
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    }
}

/// The panel shared by dialogs and popovers. Keeps the keyboard inside while it is open.
#[component]
fn Layer(class: String, title: String, onclose: EventHandler<()>, children: Element) -> Element {
    let l = use_lang();
    let mut panel: Handle = use_signal(|| None);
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
fn use_way_back() {
    use analytify_platform::focused;
    let before = use_hook(|| Rc::new(std::cell::Cell::new(Some(focused()))));
    use_drop(move || {
        if let Some(before) = before.take() {
            before.restore();
        }
    });
}

/// In the apps only the page itself knows its elements. This runs before the dialog is drawn.
#[cfg(not(target_arch = "wasm32"))]
fn use_way_back() {
    use_hook(|| {
        document::eval(
            "const opener = document.activeElement;
            const dialogs = () => document.querySelectorAll('.dialog').length;
            const before = dialogs();
            let open = false;
            new MutationObserver((_, page) => {
                if (dialogs() > before) open = true;
                else if (open) {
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
    use_way_back();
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
    let mut trigger: Handle = use_signal(|| None);
    let label = text.is_none().then(|| title.clone());
    rsx! {
        span { class: "anchor {class}",
            button {
                class: if label.is_some() { "icon-button" } else { "" },
                r#type: "button",
                "aria-haspopup": "dialog",
                "aria-expanded": open(),
                "aria-label": label,
                onmounted: move |event| trigger.set(Some(event.data())),
                onclick: move |_| open.toggle(),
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

/// Shows the latest short message. It leaves when its animation ends.
#[component]
pub fn ToastArea() -> Element {
    let mut ui = use_ui();
    let l = ui.language();
    let toast = (ui.toast)();
    rsx! {
        div { class: "toast-area", role: "status", "aria-live": "polite",
            if let Some(toast) = toast {
                div {
                    key: "{toast.text}",
                    class: "toast",
                    onanimationend: move |_| ui.toast.set(None),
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
