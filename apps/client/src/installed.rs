//! The page that the installed apps start with.

use analytify_ui::{Preferences, start_style};

/// The same page as the website. An installed app is ready within a moment, so the page is marked to
/// play the lightning strike to its end. It also gets the chosen colours right here, where the website
/// needs a script.
pub fn page(prefs: &Preferences, _on_android: bool) -> String {
    let page = include_str!("../index.html").replace("{app_title}", "Analytify");
    let page = page.replace(
        "<html lang=\"en\">",
        "<html lang=\"en\" class=\"installed\">",
    );
    let look = format!("<style>{}</style>", start_style(prefs));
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
