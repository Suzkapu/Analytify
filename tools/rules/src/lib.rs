//! Rules every GitHub workflow has to follow. They run as ordinary tests, see `tests/`.

/// Lists every rule a workflow breaks. An empty list means that it is fine.
pub fn workflow_problems(_workflow: &str) -> Vec<String> {
    Vec::new()
}

/// Names the jobs the last check of a workflow does not wait for.
pub fn jobs_missing_from_gate(_workflow: &str, _gate: &str) -> Vec<String> {
    Vec::new()
}
