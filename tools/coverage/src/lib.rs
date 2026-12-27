//! Which lines does no test run? `gaps.txt` holds how many each file may have, and nobody may add
//! one. `cargo run -p analytify-coverage` runs all tests and compares.

pub mod run;

use std::collections::{BTreeMap, BTreeSet};

/// Where the known gaps are listed.
pub const FILE: &str = "tools/coverage/gaps.txt";
const FIX: &str = "Test them, see docs/how-to/test.md.";

/// For each file its lines, and whether a test ran them.
pub type Lines = BTreeMap<String, BTreeMap<usize, bool>>;

/// The known gaps: how many lines a file may leave out, and which files nothing can measure here.
#[derive(Default, Debug, PartialEq)]
pub struct Gaps {
    allowed: BTreeMap<String, usize>,
    never: BTreeMap<String, String>,
}

impl Gaps {
    /// One file in each line: `12 path` for the lines without a test, or `never path reason`.
    pub fn read(text: &str) -> Result<Self, String> {
        let mut gaps = Self::default();
        let lines = text.lines().map(str::trim);
        for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let wrong = || format!("{FILE}: nobody understands “{line}”");
            let (first, rest) = line.split_once(' ').ok_or_else(wrong)?;
            let twice = if first == "never" {
                let (file, reason) = rest.split_once(' ').ok_or_else(wrong)?;
                gaps.never.insert(file.into(), reason.into()).is_some()
            } else {
                let count = first.parse().map_err(|_| wrong())?;
                gaps.allowed.insert(rest.into(), count).is_some()
            };
            if twice {
                return Err(format!("{FILE}: listed twice, “{line}”"));
            }
        }
        Ok(gaps)
    }

    /// The list as it is now. Files that nothing measures keep their reason.
    pub fn renewed(&self, lines: &Lines) -> String {
        let mut text = String::from(
            "# Lines that no test runs. This list only gets shorter. Renew it with\n\
             # `cargo run -p analytify-coverage -- --renew` and look at what changed.\n",
        );
        for (file, count) in lines.iter().map(|(file, l)| (file, open(l).len())) {
            if count > 0 {
                text += &format!("{count} {file}\n");
            }
        }
        text += "\n# Files that the tests on Linux can't measure, and why.\n";
        for (file, reason) in &self.never {
            text += &format!("never {file} {reason}\n");
        }
        text
    }
}

fn open(lines: &BTreeMap<usize, bool>) -> Vec<usize> {
    let open = lines.iter().filter(|(_, ran)| !**ran);
    open.map(|(line, _)| *line).collect()
}

/// `1, 3-5` for the lines 1, 3, 4 and 5.
fn short(lines: &[usize]) -> String {
    let mut parts: Vec<(usize, usize)> = Vec::new();
    for line in lines {
        match parts.last_mut() {
            Some((_, last)) if *last + 1 == *line => *last = *line,
            _ => parts.push((*line, *line)),
        }
    }
    let text = |(first, last): &(usize, usize)| match first == last {
        true => first.to_string(),
        false => format!("{first}-{last}"),
    };
    parts.iter().map(text).collect::<Vec<_>>().join(", ")
}

/// The number of lines above the tests at the end of a file.
fn before_tests(text: &str) -> usize {
    let lines: Vec<_> = text.lines().collect();
    let tests = |pair: &[&str]| pair[0] == "#[cfg(test)]" && pair[1].starts_with("mod ");
    lines.windows(2).position(tests).unwrap_or(lines.len())
}

/// Reads what `llvm-cov export --format=lcov` writes. Only the given files count, and of those only
/// what stands above their tests. The same line can appear several times, once for each program.
pub fn lines(lcov: &str, root: &str, files: &BTreeMap<String, String>) -> Lines {
    let mut found = Lines::new();
    let mut now = None;
    for line in lcov.lines() {
        if let Some(path) = line.strip_prefix("SF:") {
            let path = path.strip_prefix(root).unwrap_or(path);
            let path = path.trim_start_matches('/');
            now = files.get(path).map(|text| (path, before_tests(text)));
        }
        let Some((file, end)) = now else { continue };
        let data = line.strip_prefix("DA:").and_then(|l| l.split_once(','));
        if let Some((number, times)) = data {
            let number: usize = number.parse().unwrap_or(usize::MAX);
            if number <= end {
                let lines = found.entry(file.to_string()).or_default();
                *lines.entry(number).or_default() |= times != "0";
            }
        }
    }
    found
}

/// Whether there is something in a file that could run. A trait may only name its functions.
fn does_something(text: &str) -> bool {
    let code = text.lines().take(before_tests(text)).map(str::trim_start);
    let mut code = code.filter(|line| !line.starts_with("//") && !line.ends_with(';'));
    code.any(|line| line.starts_with("fn ") || line.contains(" fn "))
}

/// Everything that got worse. Empty if nothing did.
pub fn problems(lines: &Lines, files: &BTreeMap<String, String>, gaps: &Gaps) -> Vec<String> {
    let mut found = Vec::new();
    for (file, lines) in lines {
        let open = open(lines);
        let allowed = gaps.allowed.get(file).copied().unwrap_or(0);
        if open.len() > allowed {
            found.push(format!(
                "{file}: {} lines without a test, {allowed} were known. {FIX}\n  Lines {}",
                open.len(),
                short(&open)
            ));
        }
        if gaps.never.contains_key(file) {
            found.push(format!(
                "{file} is measured now. Take its line out of {FILE}."
            ));
        }
    }
    for (file, text) in files {
        let known = lines.contains_key(file) || gaps.never.contains_key(file);
        if !known && does_something(text) {
            found.push(format!(
                "{file}: no test program contains this file. {FIX} \
                 If that is impossible on Linux, add “never {file} reason” to {FILE}."
            ));
        }
    }
    let listed: BTreeSet<_> = gaps.allowed.keys().chain(gaps.never.keys()).collect();
    for file in listed.into_iter().filter(|file| !files.contains_key(*file)) {
        found.push(format!(
            "{file} is gone. Take its line out of {FILE}, or give it the new name."
        ));
    }
    found
}

/// The share of lines that a test runs, for each area and for everything.
pub fn table(lines: &Lines) -> String {
    let mut areas: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for (file, lines) in lines {
        let area = file.split("/src/").next().unwrap_or(file);
        for name in [area, "Everything"] {
            let (ran, all) = areas.entry(name.to_string()).or_default();
            *ran += lines.len() - open(lines).len();
            *all += lines.len();
        }
    }
    let mut text = String::from("| Area | Lines a test runs |\n| --- | --- |\n");
    for (area, (ran, all)) in areas {
        let tenths = ran * 1000 / all;
        text += &format!("| {area} | {}.{}% |\n", tenths / 10, tenths % 10);
    }
    text
}
