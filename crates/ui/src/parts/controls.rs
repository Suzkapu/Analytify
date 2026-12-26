use super::{Icon, Symbol, use_turn};
use dioxus::prelude::*;

/// A row of choices where exactly one is active.
#[component]
pub fn Segmented<T: Clone + PartialEq + 'static>(
    label: String,
    options: Vec<(T, String)>,
    value: T,
    /// Uses the full width with equal parts.
    #[props(default)]
    wide: bool,
    /// Tabs on a line instead of a filled bar, for switching a whole page.
    #[props(default)]
    line: bool,
    onchange: EventHandler<T>,
) -> Element {
    let way = use_turn(options.iter().position(|(option, _)| *option == value));
    rsx! {
        div {
            class: if line { "line-tabs slider" } else { "segmented slider" },
            class: "{way}",
            class: if wide { "wide" },
            role: "group",
            "aria-label": label,
            for (index, (option, text)) in options.into_iter().enumerate() {
                button {
                    key: "{index}",
                    r#type: "button",
                    "aria-pressed": option == value,
                    onclick: move |_| onchange.call(option.clone()),
                    "{text}"
                }
            }
        }
    }
}

#[component]
pub fn Switch(
    label: String,
    #[props(default)] hint: String,
    checked: bool,
    #[props(default)] disabled: bool,
    onchange: EventHandler<bool>,
) -> Element {
    rsx! {
        button {
            class: "switch-row",
            r#type: "button",
            role: "switch",
            "aria-checked": checked,
            disabled,
            onclick: move |_| onchange.call(!checked),
            span { class: "grow",
                span { class: "label", "{label}" }
                if !hint.is_empty() {
                    small { "{hint}" }
                }
            }
            span { class: "switch", "aria-hidden": "true" }
        }
    }
}

/// One entry in a list of choices. Used for sort orders, days, people and songs.
#[component]
pub fn Check(checked: bool, onclick: EventHandler<()>, children: Element) -> Element {
    rsx! {
        button {
            class: "check-row",
            r#type: "button",
            "aria-pressed": checked,
            onclick: move |_| onclick.call(()),
            span { class: "tick", "aria-hidden": "true",
                if checked {
                    Symbol { icon: Icon::Check }
                }
            }
            span { class: "grow", {children} }
        }
    }
}

/// One entry in a list where exactly one can be chosen, for example a person to share with.
#[component]
pub fn OneOf(
    /// The same for every entry of a list and different from other lists on the page.
    group: String,
    checked: bool,
    onclick: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        label { class: "check-row one-of",
            input {
                class: "sr",
                r#type: "radio",
                name: "{group}",
                checked,
                onchange: move |_| onclick.call(()),
            }
            span { class: "tick", "aria-hidden": "true",
                if checked {
                    Symbol { icon: Icon::Check }
                }
            }
            span { class: "grow", {children} }
        }
    }
}

/// One entry of a menu where exactly one is active. The active one ends with a check.
#[component]
pub fn Choice(chosen: bool, onclick: EventHandler<()>, children: Element) -> Element {
    rsx! {
        button {
            class: "choice-row",
            r#type: "button",
            "aria-pressed": chosen,
            onclick: move |_| onclick.call(()),
            span { class: "grow", {children} }
            if chosen {
                Symbol { icon: Icon::Check }
            }
        }
    }
}

/// An active filter. Pressing it removes the filter.
#[component]
pub fn Chip(text: String, remove: String, onremove: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "chip",
            r#type: "button",
            "aria-label": "{remove}: {text}",
            onclick: move |_| onremove.call(()),
            "{text}"
            Symbol { icon: Icon::Close }
        }
    }
}

/// Buttons to move an entry up or down. Works with touch and keyboard without dragging.
#[component]
pub fn Steps(
    name: String,
    up: String,
    down: String,
    first: bool,
    last: bool,
    onmove: EventHandler<bool>,
) -> Element {
    rsx! {
        span { class: "steps",
            button {
                class: "icon-button plain",
                r#type: "button",
                "aria-label": "{name}: {up}",
                disabled: first,
                onclick: move |_| onmove.call(false),
                Symbol { icon: Icon::Up }
            }
            button {
                class: "icon-button plain",
                r#type: "button",
                "aria-label": "{name}: {down}",
                disabled: last,
                onclick: move |_| onmove.call(true),
                Symbol { icon: Icon::Down }
            }
        }
    }
}
