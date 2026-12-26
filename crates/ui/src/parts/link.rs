use super::trail::{go_up, leave_page, open_page};
use dioxus::{prelude::*, router::NavigationTarget};

/// Leads to another page of the app. Does the same as the link of the router, which also reports its own
/// arrival on every page. In the installed apps each report stops the page until the app has answered.
#[component]
pub fn Link(
    #[props(into)] to: NavigationTarget,
    class: Option<String>,
    /// Leads to the page above, see [`go_up`].
    #[props(default)]
    up: bool,
    /// Leads to the page before, or to this one if the app started here, see [`leave_page`].
    #[props(default)]
    back: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let router = router();
    let (address, inside) = match &to {
        NavigationTarget::Internal(path) => (router.prefix().unwrap_or_default() + path, true),
        NavigationTarget::External(address) => (address.clone(), false),
    };
    let here =
        matches!(&to, NavigationTarget::Internal(path) if *path == router.full_route_string());
    // Two values for the same attribute would take each other away as soon as one of them changes.
    let marked = attributes.iter().any(|a| a.name == "aria-current");
    rsx! {
        a {
            class,
            href: address,
            rel: if !inside { "noopener noreferrer" },
            "aria-current": if here && !marked { "page" },
            // The script of the page then leads to the top.
            "data-here": if here { "true" },
            onclick: move |event| {
                // Everything else belongs to the browser, such as opening a new tab.
                let plain = event.modifiers().is_empty()
                    && event.trigger_button() == Some(dioxus_elements::input_data::MouseButton::Primary);
                let NavigationTarget::Internal(path) = &to else {
                    return;
                };
                if !plain {
                    return;
                }
                event.prevent_default();
                match (here, up, back) {
                    (true, ..) => {}
                    (_, true, _) => go_up(path),
                    (_, _, true) => leave_page(path),
                    _ => open_page(path),
                }
            },
            ..attributes,
            {children}
        }
    }
}
