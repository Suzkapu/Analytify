//! The window of the desktop and Android apps.

use analytify_ui::Theme;
use dioxus::prelude::*;

#[cfg(not(feature = "mobile"))]
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
#[cfg(feature = "mobile")]
use dioxus::mobile::{Config, WindowBuilder};

#[cfg(not(feature = "mobile"))]
const SIZE: LogicalSize<f64> = LogicalSize::new(1180.0, 820.0);

/// Starts with the same page as the website, including the animation while the app loads.
pub fn launch() {
    let window = WindowBuilder::new().with_title("Analytify");
    #[cfg(not(feature = "mobile"))]
    let window = window
        .with_inner_size(SIZE)
        .with_min_inner_size(LogicalSize::new(320.0, 480.0));
    // What shows before the page itself. It can't ask the system for light or dark yet.
    let prefs = crate::app::saved_preferences();
    let background = prefs.active_background(analytify_platform::prefers_dark());
    let [red, green, blue] = Theme::new(prefs.palette, background).page.bytes();
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_background_color((red, green, blue, 0xff))
        .with_disable_context_menu(!cfg!(debug_assertions))
        .with_custom_event_handler({
            let mut slow = std::process::Command::new("getprop")
                .arg("debug.slow")
                .output()
                .is_ok_and(|answer| answer.stdout.starts_with(b"1"));
            move |event, _| {
                if slow && matches!(event, dioxus::mobile::tao::event::Event::Resumed) {
                    slow = false;
                    eprintln!("the loop is busy now");
                    std::thread::sleep(std::time::Duration::from_secs(6));
                    eprintln!("the loop goes on");
                }
            }
        })
        .with_custom_index(crate::installed::page(&prefs, cfg!(feature = "mobile")));
    LaunchBuilder::new()
        .with_cfg(config)
        .launch(crate::app::App);
}

/// Fills a screen that is too small for the usual window. Otherwise the navigation at the bottom
/// ends up behind the taskbar.
#[cfg(not(feature = "mobile"))]
pub fn use_fitting_window() {
    use_hook(|| {
        // Tests draw the page without a window.
        let Some(window) = try_consume_context::<dioxus::desktop::DesktopContext>() else {
            return;
        };
        let screen = window.current_monitor();
        if screen.is_some_and(|screen| !has_room(screen.size().to_logical(screen.scale_factor()))) {
            window.set_maximized(true);
        }
    });
}

/// Whether the usual window fits next to a title bar and a taskbar.
#[cfg(not(feature = "mobile"))]
fn has_room(screen: LogicalSize<f64>) -> bool {
    screen.width >= SIZE.width && screen.height >= SIZE.height + 100.0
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

/// Keeps the app awake while it is on the screen. The window library loses a wake-up that arrives
/// together with a change of the window, such as the return from the browser. The next task then waits
/// in its queue until something else happens, for example the one that takes the answer of a sign-in. A
/// message from the page makes it catch up.
///
/// tao 0.37.1 fixes this and comes with Dioxus 0.8, so this can go then. Without it about one sign-in in
/// eleven stood still in the emulator with Android 14, with it 0 of 60.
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

#[cfg(all(test, not(feature = "mobile")))]
mod tests {
    use super::*;

    #[test]
    fn a_small_laptop_gets_a_window_that_fits() {
        assert!(has_room(LogicalSize::new(1920.0, 1080.0)));
        assert!(!has_room(LogicalSize::new(1366.0, 768.0)));
        assert!(!has_room(LogicalSize::new(1024.0, 1366.0)));
    }
}
