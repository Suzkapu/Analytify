//! Each rule has to notice a workflow that breaks it.

use analytify_rules::{jobs_missing_from_gate, workflow_problems};

const GOOD: &str = "\
name: Good
on:
  push:
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    timeout-minutes: 5
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
      - name: Show the branch
        env:
          BRANCH: ${{ github.head_ref }}
        run: |
          echo \"$BRANCH\"
          echo \"${{ github.sha }}\"
  shared:
    uses: ./.github/workflows/checks.yml
";

/// Breaks the good workflow in one place and expects exactly one complaint about it.
fn expect_problem(from: &str, to: &str, about: &str) {
    assert!(GOOD.contains(from), "the sample no longer contains {from}");
    let problems = workflow_problems(&GOOD.replacen(from, to, 1));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains(about), "{problems:?}");
}

#[test]
fn a_good_workflow_has_no_problems() {
    assert_eq!(workflow_problems(GOOD), Vec::<String>::new());
}

#[test]
fn an_action_must_be_pinned_to_a_full_commit() {
    let pinned = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";
    expect_problem(pinned, "actions/checkout@v7", "actions/checkout@v7");
    expect_problem(
        pinned,
        "actions/checkout@3d3c42e",
        "actions/checkout@3d3c42e",
    );
    expect_problem(pinned, "actions/checkout", "actions/checkout");
}

#[test]
fn code_from_strangers_must_not_run_with_our_rights() {
    expect_problem("  push:", "  pull_request_target:", "pull_request_target");
    expect_problem("  push:", "  workflow_run:", "workflow_run");
}

#[test]
fn events_can_also_be_written_on_one_line() {
    expect_problem(
        "on:\n  push:\n  workflow_dispatch:",
        "on: [pull_request_target, workflow_dispatch]",
        "pull_request_target",
    );
}

#[test]
fn secrets_must_not_meet_pull_requests() {
    let with_secret = GOOD.replace("${{ github.head_ref }}", "${{ secrets.KEY }}");
    assert_eq!(workflow_problems(&with_secret), Vec::<String>::new());
    let problems = workflow_problems(&with_secret.replacen("push:", "pull_request:", 1));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("secret"), "{problems:?}");
}

#[test]
fn a_workflow_starts_with_read_rights_only() {
    expect_problem("permissions:\n  contents: read\n", "", "permissions");
    expect_problem("contents: read", "contents: write", "permissions");
    expect_problem(
        "contents: read",
        "contents: read\n  issues: write",
        "permissions",
    );
    expect_problem(
        "permissions:\n  contents: read",
        "permissions: write-all",
        "permissions",
    );
}

#[test]
fn a_workflow_may_start_without_any_rights() {
    let text = GOOD.replacen("permissions:\n  contents: read\n", "permissions: {}\n", 1);
    assert_eq!(workflow_problems(&text), Vec::<String>::new());
}

#[test]
fn outside_text_must_not_become_part_of_a_command() {
    for text in [
        "github.head_ref",
        "github.event.pull_request.title",
        "github.ref_name",
        "inputs.task",
    ] {
        expect_problem("${{ github.sha }}", &format!("${{{{ {text} }}}}"), text);
    }
    expect_problem(
        "        run: |\n          echo \"$BRANCH\"\n          echo \"${{ github.sha }}\"",
        "        run: echo ${{github.head_ref}}",
        "github.head_ref",
    );
}

#[test]
fn outside_text_is_fine_in_env_after_a_command() {
    let step = "      - run: echo \"$TASK\"\n        env:\n          TASK: ${{ inputs.task }}\n";
    let text = GOOD.replacen("  shared:", &format!("{step}  shared:"), 1);
    assert_eq!(workflow_problems(&text), Vec::<String>::new());
}

#[test]
fn a_job_can_be_called_run() {
    let text = GOOD.replacen("  build:\n", "  run:\n    name: ${{ inputs.task }}\n", 1);
    assert_eq!(workflow_problems(&text), Vec::<String>::new());
}

#[test]
fn steps_without_extra_indentation_are_checked_too() {
    let job = "  flat:\n    timeout-minutes: 5\n    steps:\n    - run: echo ${{ inputs.task }}\n";
    expect_problem("  shared:", &format!("{job}  shared:"), "inputs.task");
}

#[test]
fn a_job_needs_a_time_limit() {
    expect_problem("    timeout-minutes: 5\n", "", "build");
}

#[test]
fn a_workflow_can_be_started_by_hand() {
    expect_problem("  workflow_dispatch:\n", "", "workflow_dispatch");
}

#[test]
fn comments_are_not_commands() {
    let text = GOOD.replacen("jobs:", "# never use pull_request_target or a@v1\njobs:", 1);
    assert_eq!(workflow_problems(&text), Vec::<String>::new());
}

#[test]
fn the_gate_waits_for_every_job() {
    let gate = |needs: &str| {
        format!(
            "{GOOD}  gate:\n    needs: {needs}\n    runs-on: ubuntu-24.04\n    timeout-minutes: 5\n"
        )
    };
    assert_eq!(
        jobs_missing_from_gate(&gate("[build, shared]"), "gate"),
        Vec::<String>::new()
    );
    assert_eq!(jobs_missing_from_gate(&gate("[build]"), "gate"), ["shared"]);
    assert_eq!(jobs_missing_from_gate(&gate("build"), "gate"), ["shared"]);
    assert_eq!(jobs_missing_from_gate(GOOD, "gate"), ["build", "shared"]);
}
