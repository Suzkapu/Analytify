//! Scrobblers rarely send an ID for a song. Its name takes that place, reduced to what every
//! service writes the same way.

/// What stands between two artists.
const NEXT: [&str; 3] = [",", ";", " & "];
/// What stands before a guest.
const WITH: [&str; 5] = [" feat. ", " feat ", " ft. ", " ft ", " featuring "];
/// The same at the start of a bracket.
const GUEST: [&str; 5] = ["feat. ", "feat ", "ft. ", "ft ", "featuring "];

/// Small letters and single spaces. A slash separates the artist from the title.
fn plain(text: &str) -> String {
    let text = text.to_lowercase().replace('/', " ");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The part before the first of these marks, unless nothing would be left.
fn before<'a>(text: &'a str, marks: &[&str]) -> &'a str {
    let end = marks.iter().filter_map(|mark| text.find(mark)).min();
    let first = text[..end.unwrap_or(text.len())].trim();
    if first.is_empty() { text } else { first }
}

pub fn artist(name: &str) -> String {
    before(&plain(name), &[&NEXT[..], &WITH].concat()).into()
}

/// The title without a guest, who often only stands there at one service.
fn title(name: &str) -> String {
    let name = plain(name);
    let mut left = name.clone();
    for (open, close) in [('(', ')'), ('[', ']')] {
        let guest = |at: &usize| GUEST.iter().any(|mark| left[at + 1..].starts_with(mark));
        let start = left.match_indices(open).map(|(at, _)| at).find(guest);
        if let Some(start) = start {
            let end = left[start..].find(close).map(|end| start + end + 1);
            left.replace_range(start..end.unwrap_or(left.len()), " ");
            left = plain(&left);
        }
    }
    if left.is_empty() {
        return name;
    }
    before(&left, &WITH).into()
}

/// The same for everyone who hears this song. `None` if a name is missing.
pub fn id(by: &str, name: &str) -> Option<String> {
    let (artist, title) = (artist(by), title(name));
    (!artist.is_empty() && !title.is_empty()).then(|| format!("{artist}/{title}"))
}
