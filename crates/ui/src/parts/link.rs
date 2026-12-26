use dioxus::{prelude::*, router::NavigationTarget};

/// Leads to another page of the app. Does the same as the link of the router, which also reports its own
/// arrival on every page. In the installed apps each report stops the page until the app has answered.
#[component]
pub fn Link(
    #[props(into)] to: NavigationTarget,
    class: Option<String>,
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
    rsx! {
        a {
            class,
            href: address,
            rel: if !inside { "noopener noreferrer" },
            "aria-current": if here { "page" },
            onclick: move |event| {
                // Everything else belongs to the browser, such as opening a new tab.
                let plain = event.modifiers().is_empty()
                    && event.trigger_button() == Some(dioxus_elements::input_data::MouseButton::Primary);
                if inside && plain {
                    event.prevent_default();
                    router.push(to.clone());
                }
            },
            ..attributes,
            {children}
        }
    }
}
