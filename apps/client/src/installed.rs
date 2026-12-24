//! The page that the installed apps start with.

/// The same page as the website. An installed app is ready within a moment, so the page is marked to
/// play the lightning strike to its end.
pub fn page() -> String {
    include_str!("../index.html")
        .replace("{app_title}", "Analytify")
        .replace(
            "<html lang=\"en\">",
            "<html lang=\"en\" class=\"installed\">",
        )
}
