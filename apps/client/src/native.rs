//! The window of the desktop and Android apps.

use dioxus::prelude::*;

#[cfg(not(feature = "mobile"))]
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
#[cfg(feature = "mobile")]
use dioxus::mobile::{Config, WindowBuilder};

/// Starts with the same page as the website, including the animation while the app loads.
pub fn launch() {
    let window = WindowBuilder::new().with_title("Analytify");
    #[cfg(not(feature = "mobile"))]
    let window = window
        .with_inner_size(LogicalSize::new(1180.0, 820.0))
        .with_min_inner_size(LogicalSize::new(320.0, 480.0));
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_background_color((0x1c, 0x1c, 0x1c, 0xff))
        .with_disable_context_menu(!cfg!(debug_assertions))
        .with_custom_index(include_str!("../index.html").replace("{app_title}", "Analytify"));
    LaunchBuilder::new()
        .with_cfg(config)
        .launch(crate::app::App);
}

/// Follows the light or dark mode of the system. Only the page can see it.
pub fn use_system_dark(mut dark: Signal<bool>) {
    use_future(move || async move {
        let mut page = document::eval(
            "const query = matchMedia('(prefers-color-scheme: dark)');
            query.onchange = () => dioxus.send(query.matches);
            dioxus.send(query.matches);
            await new Promise(() => {});",
        );
        while let Ok(now) = page.recv().await {
            dark.set(now);
        }
    });
}

/// Lets Android show its menu to paste, copy and select when a finger is held on the page. The
/// window library stops that menu in every finished app, because on a desktop it would also offer
/// to reload the page. Its listener sits on the document, so this one on the window comes first.
#[cfg(feature = "mobile")]
pub fn use_text_menu() {
    use_hook(|| {
        document::eval(
            "window.addEventListener('contextmenu', (event) => event.stopImmediatePropagation(), true);",
        );
    });
}

/// Keeps the app awake while it is on the screen. The window library can miss a wake-up that arrives
/// together with a change of the window, such as the return from the browser. Everything that waits,
/// for example for the answer of a sign-in, would then stand still until the next touch. A message from
/// the page makes it catch up.
#[cfg(feature = "mobile")]
pub fn use_wakefulness() {
    use_future(|| async {
        let mut page = document::eval(
            "setInterval(() => { if (!document.hidden) dioxus.send(true); }, 1000);
            await new Promise(() => {});",
        );
        while page.recv::<bool>().await.is_ok() {}
    });
}

/// The back button of Android closes a dialog, then goes back one page, then leaves the app.
/// `MainActivity.kt` announces it to the page.
#[cfg(feature = "mobile")]
pub fn use_back_button() {
    use_future(|| async {
        let mut page = document::eval(
            "window.addEventListener('analytify-back', () => {
                const layer = [...document.querySelectorAll('.overlay, .popover')].pop();
                if (!layer) return dioxus.send(true);
                const inside = layer.contains(document.activeElement);
                (inside ? document.activeElement : layer).dispatchEvent(
                    new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true }));
            });
            await new Promise(() => {});",
        );
        while page.recv::<bool>().await.is_ok() {
            let navigator = navigator();
            if navigator.can_go_back() {
                navigator.go_back();
            } else {
                analytify_platform::leave_app();
            }
        }
    });
}
