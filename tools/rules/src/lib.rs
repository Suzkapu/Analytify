//! Rules every GitHub workflow has to follow. They run as ordinary tests, see `tests/`.
//!
//! The reader only knows the plain YAML style used in `.github/workflows`: two spaces per level,
//! one key per line.

/// Events that run code from strangers with the rights and secrets of this repository.
const DANGEROUS_EVENTS: [&str; 2] = ["pull_request_target", "workflow_run"];

/// Values somebody else can choose, such as the name of a branch. Pasted into a command they
/// could run as code, so they have to go through `env`.
const OUTSIDE_TEXT: [&str; 4] = [
    "github.event.",
    "github.head_ref",
    "github.ref_name",
    "inputs.",
];

struct Line<'a> {
    indent: usize,
    text: &'a str,
}

/// Every line with content. Comments are left out.
fn lines(workflow: &str) -> Vec<Line<'_>> {
    workflow
        .lines()
        .map(|line| Line {
            indent: line.len() - line.trim_start().len(),
            text: line.trim(),
        })
        .filter(|line| !line.text.is_empty() && !line.text.starts_with('#'))
        .collect()
}

/// The lines below a top-level key and the value on the same line.
fn section<'l, 'a>(lines: &'l [Line<'a>], key: &str) -> Option<(&'a str, &'l [Line<'a>])> {
    let start = lines.iter().position(|line| {
        line.indent == 0
            && line
                .text
                .strip_prefix(key)
                .is_some_and(|rest| rest.starts_with(':'))
    })?;
    let value = lines[start].text[key.len() + 1..].trim();
    let below = &lines[start + 1..];
    let end = below
        .iter()
        .position(|line| line.indent == 0)
        .unwrap_or(below.len());
    Some((value, &below[..end]))
}

/// Splits `[a, b]` or `a` into its names.
fn names(value: &str) -> Vec<&str> {
    value
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect()
}

fn events<'a>(lines: &[Line<'a>]) -> Vec<&'a str> {
    let Some((value, below)) = section(lines, "on") else {
        return Vec::new();
    };
    let keys = below.iter().filter(|line| line.indent == 2);
    names(value)
        .into_iter()
        .chain(keys.filter_map(|line| Some(line.text.split_once(':')?.0)))
        .collect()
}

/// The name of each job with the lines that belong to it.
fn jobs<'l, 'a>(lines: &'l [Line<'a>]) -> Vec<(&'a str, &'l [Line<'a>])> {
    let Some((_, below)) = section(lines, "jobs") else {
        return Vec::new();
    };
    let starts: Vec<_> = (0..below.len()).filter(|&i| below[i].indent == 2).collect();
    starts
        .iter()
        .enumerate()
        .map(|(n, &start)| {
            let end = starts.get(n + 1).copied().unwrap_or(below.len());
            (below[start].text.trim_end_matches(':'), &below[start..end])
        })
        .collect()
}

/// The value of a key inside a job, for example what it needs.
fn setting<'a>(job: &[Line<'a>], key: &str) -> Option<&'a str> {
    job.iter()
        .filter(|line| line.indent == 4)
        .find_map(|line| line.text.strip_prefix(key)?.strip_prefix(':'))
        .map(str::trim)
}

/// The first column a key of a step can have. A job can be called `run` too, but it stands further
/// left.
const STEP_COLUMN: usize = 6;

/// All lines that end up in a shell.
fn commands<'a>(lines: &[Line<'a>]) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut block = None;
    for line in lines {
        if block.is_some_and(|column| line.indent > column) {
            found.push(line.text);
            continue;
        }
        block = None;
        let key = line.text.trim_start_matches("- ");
        let column = line.indent + line.text.len() - key.len();
        if column < STEP_COLUMN {
            continue;
        }
        if let Some(command) = key.strip_prefix("run:") {
            block = Some(column);
            found.push(command.trim());
        }
    }
    found
}

/// The contents of every `${{ … }}` in a line.
fn expressions(text: &str) -> impl Iterator<Item = &str> {
    text.split("${{")
        .skip(1)
        .map(|rest| rest.split("}}").next().unwrap_or(rest).trim())
}

fn is_pinned(action: &str) -> bool {
    action.starts_with("./")
        || action.split_once('@').is_some_and(|(_, version)| {
            version.len() == 40 && version.bytes().all(|b| b.is_ascii_hexdigit())
        })
}

/// Lists every rule a workflow breaks. An empty list means that it is fine.
pub fn workflow_problems(workflow: &str) -> Vec<String> {
    let lines = lines(workflow);
    let events = events(&lines);
    let mut problems = Vec::new();

    for event in &events {
        if DANGEROUS_EVENTS.contains(event) {
            problems.push(format!(
                "the event {event} runs code from strangers with our rights"
            ));
        }
    }
    if !events.contains(&"workflow_dispatch") {
        problems.push("add workflow_dispatch, so that it can be started by hand".into());
    }
    let uses_secrets = lines
        .iter()
        .flat_map(|line| expressions(line.text))
        .any(|expression| expression.contains("secrets."));
    if uses_secrets && events.contains(&"pull_request") {
        problems.push("a workflow for pull requests must not use a secret".into());
    }

    let read_only = section(&lines, "permissions").is_some_and(|(value, below)| {
        value == "{}" || (value.is_empty() && below.len() == 1 && below[0].text == "contents: read")
    });
    if !read_only {
        problems.push(
            "start with permissions of only 'contents: read' or none, and give a single job more"
                .into(),
        );
    }

    for line in &lines {
        let key = line.text.trim_start_matches("- ");
        if let Some(action) = key.strip_prefix("uses:") {
            let action = action.split(" #").next().unwrap_or(action).trim();
            if !is_pinned(action) {
                problems.push(format!("pin {action} to a full commit"));
            }
        }
    }
    for expression in commands(&lines).into_iter().flat_map(expressions) {
        if OUTSIDE_TEXT.iter().any(|text| expression.contains(text)) {
            problems.push(format!(
                "pass {expression} through env instead of writing it into a command"
            ));
        }
    }
    for (name, job) in jobs(&lines) {
        if setting(job, "uses").is_none() && setting(job, "timeout-minutes").is_none() {
            problems.push(format!("give the job {name} a timeout-minutes"));
        }
    }
    problems
}

/// Names the jobs the last check of a workflow does not wait for.
pub fn jobs_missing_from_gate(workflow: &str, gate: &str) -> Vec<String> {
    let lines = lines(workflow);
    let jobs = jobs(&lines);
    let waits_for = jobs
        .iter()
        .find(|(name, _)| *name == gate)
        .and_then(|(_, job)| setting(job, "needs"))
        .map(names)
        .unwrap_or_default();
    jobs.iter()
        .map(|(name, _)| *name)
        .filter(|name| *name != gate && !waits_for.contains(name))
        .map(str::to_owned)
        .collect()
}
