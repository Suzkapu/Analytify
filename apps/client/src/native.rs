//! The window of the desktop and Android apps.

#[cfg(all(not(feature = "mobile"), target_os = "linux"))]
use crate::frame::{Edge, Frame, WATCH, Wish};
use analytify_ui::{Move, Theme};
use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc};

#[cfg(not(feature = "mobile"))]
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
#[cfg(feature = "mobile")]
use dioxus::mobile::{Config, WindowBuilder};

#[cfg(not(feature = "mobile"))]
const SIZE: LogicalSize<f64> = LogicalSize::new(1180.0, 820.0);

/// Starts with the same page as the website, including the animation while the app loads.
pub fn launch() {
    #[cfg(all(not(feature = "mobile"), target_os = "linux"))]
    let graphics_card = analytify_platform::graphics::prepare();
    let window = WindowBuilder::new().with_title("Analytify");
    #[cfg(not(feature = "mobile"))]
    let window = window
        .with_inner_size(SIZE)
        .with_min_inner_size(LogicalSize::new(320.0, 480.0));
    // The title bar of the window library is tall and takes its icons from the computer, which not
    // every one has. See `frame.rs` for the buttons.
    #[cfg(all(not(feature = "mobile"), target_os = "linux"))]
    let window = window.with_decorations(false);
    // What shows before the page itself. It can't ask the system for light or dark yet.
    let prefs = crate::app::saved_preferences();
    let background = prefs.active_background(analytify_platform::prefers_dark());
    let [red, green, blue] = Theme::new(prefs.palette, background).page.bytes();
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_background_color((red, green, blue, 0xff))
        .with_disable_context_menu(!cfg!(debug_assertions))
        .with_custom_index(crate::installed::page(&prefs, cfg!(feature = "mobile")));
    #[cfg(all(not(feature = "mobile"), target_os = "linux"))]
    let config = config.with_disable_dma_buf_on_wayland(!graphics_card);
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

/// Tells the next start that drawing works here. A page that never gets to the screen doesn't get to its
/// second picture either.
#[cfg(all(not(feature = "mobile"), target_os = "linux"))]
pub fn use_shown() {
    use_future(|| async {
        let mut page = document::eval(
            "requestAnimationFrame(() => requestAnimationFrame(() => dioxus.send(true)));
            await new Promise(() => {});",
        );
        if page.recv::<bool>().await.is_ok() {
            // The driver may still refuse the first pictures.
            analytify_platform::pause(std::time::Duration::from_secs(2)).await;
            analytify_platform::graphics::works();
        }
    });
}

/// Lets the buttons and edges in the page act on the window.
#[cfg(all(not(feature = "mobile"), target_os = "linux"))]
pub fn use_frame() {
    use dioxus::desktop::{WindowEvent, tao, use_wry_event_handler, window};
    use tao::window::ResizeDirection;

    fn act(wish: Wish) {
        let window = window();
        // The desktop may refuse to move a window, for example one that is tiled.
        let _ = match wish {
            Wish::Minimise => return window.set_minimized(true),
            Wish::Maximise => return window.toggle_maximized(),
            Wish::Close => return window.close(),
            Wish::Move => window.drag_window(),
            Wish::Resize(edge) => window.drag_resize_window(match edge {
                Edge::North => ResizeDirection::North,
                Edge::East => ResizeDirection::East,
                Edge::South => ResizeDirection::South,
                Edge::West => ResizeDirection::West,
                Edge::NorthEast => ResizeDirection::NorthEast,
                Edge::SouthEast => ResizeDirection::SouthEast,
                Edge::SouthWest => ResizeDirection::SouthWest,
                Edge::NorthWest => ResizeDirection::NorthWest,
            }),
        };
    }

    let mut maximised = use_hook(|| Frame::provide(act)).maximised;
    // The desktop can change the size too, for example with a shortcut.
    use_wry_event_handler(move |event, _| {
        if let tao::event::Event::WindowEvent {
            event: WindowEvent::Resized(_),
            ..
        } = event
        {
            let now = window().is_maximized();
            if *maximised.peek() != now {
                maximised.set(now);
            }
        }
    });
    use_future(|| async {
        let mut page = document::eval(WATCH);
        while let Ok(text) = page.recv::<String>().await {
            if let Some(wish) = Wish::parse(&text) {
                act(wish);
            }
        }
    });
}

/// Whether the usual window fits next to a title bar and a taskbar.
#[cfg(not(feature = "mobile"))]
fn has_room(screen: LogicalSize<f64>) -> bool {
    screen.width >= SIZE.width && screen.height >= SIZE.height + 100.0
}

/// Waits until the strike of the start had its time. Says no if the start is almost over by then, for
/// example on a slow device.
pub async fn strike_over() -> bool {
    let mut page = document::eval(
        "setTimeout(() => dioxus.send(performance.now() < 1550), 1200 - performance.now());
        await new Promise(() => {});",
    );
    page.recv().await.unwrap_or(false)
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

/// Notices when someone comes back to the app. Only the page is told.
pub fn use_return(mut returned: Signal<u32>) {
    use_future(move || async move {
        let mut page = document::eval(
            "document.addEventListener('visibilitychange', () => {
                if (!document.hidden) dioxus.send(true);
            });
            await new Promise(() => {});",
        );
        while page.recv::<bool>().await.is_ok() {
            returned += 1;
        }
    });
}

/// Shows a page at its top, or where it was left when Back leads to it. A browser does that on its own,
/// but the history of an installed app knows no places. See `openPage` in the script of the start.
pub fn use_places(path: String, moved: Option<Move>) {
    let latest = use_hook(|| Rc::new(Cell::new(None)));
    if moved.is_some() {
        latest.set(moved);
    }
    // Only now the page shows the new content.
    use_effect(use_reactive!(|path| {
        let _ = path;
        if let Some(Move { from, to, back }) = latest.take() {
            document::eval(&format!("openPage({from}, {to}, {back})"));
        }
    }));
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
            if navigator().can_go_back() {
                analytify_ui::go_back();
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
