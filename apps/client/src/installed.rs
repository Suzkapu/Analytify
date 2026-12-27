//! The page that the installed apps start with.

use analytify_ui::{Preferences, start_style};

/// Keeps the Android app awake while it is on the screen. The window library loses a wake-up that arrives
/// together with a change of the window. The next task then waits in its queue until something else
/// happens. That can be the one that draws the app after the start, or the one that takes the answer of a
/// sign-in after the return from the browser. An empty message once a second makes it catch up. It is
/// part of the page, because a start that hangs never gets to run anything of the app itself.
///
/// tao 0.37.1 fixes this and comes with Dioxus 0.8, so this can go then. In the emulator with Android 14
/// about one sign-in in eleven stood still without a message, with it 0 of 60. When the coincidence was
/// forced at the start, every start stayed on the logo without it and none with it.
const AWAKE: &str = r#"<script>
setInterval(() => {
  if (!document.hidden) window.ipc.postMessage('{"method":"user_event","params":null}');
}, 1000);
</script>"#;

/// Answers a touch in the page itself. The rest of the file finds no colours to apply in an app.
const TOUCH: &str = include_str!("../public/assets/start-410eb562.js");

/// Changes the page as soon as the app says so. Dioxus 0.7 otherwise keeps every change until the next
/// picture, so a click shows one picture later than on the website, and nothing changes while the window
/// is hidden. The field is meant for tests without a window and does nothing else.
const AT_ONCE: &str = r#"<script>
addEventListener("load", () => (window.interpreter.headless = true));
</script>"#;

/// The same page as the website. An installed app is ready within a moment, so the page is marked to
/// play the lightning strike to its end. It also gets the chosen colours right here, where the website
/// needs a script.
pub fn page(prefs: &Preferences, on_android: bool) -> String {
    let page = include_str!("../index.html").replace("{app_title}", "Analytify");
    let page = page.replace(
        "<html lang=\"en\">",
        "<html lang=\"en\" class=\"installed\">",
    );
    let awake = if on_android { AWAKE } else { "" };
    let look = format!(
        "<style>{}</style><script>{TOUCH}</script>{AT_ONCE}{awake}",
        start_style(prefs)
    );
    page.lines()
        .map(|line| {
            if line.contains("<script") {
                &look
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
