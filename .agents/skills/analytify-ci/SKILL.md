---
name: analytify-ci
description: "Plan or review Analytify GitHub Actions, Rust build matrices, test gates, cache isolation and build performance."
---

# Build and test pipelines

Start with [the project plan](../../../docs/how-to/build.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Start with the event, changed paths and dependency graph. Check the planned target table against actual workspace members and workflow files. If workflows do not exist, present a design and label it as such.

- Distinguish docs-only, mixed, platform-specific and shared changes. Include affected dependants. If the impact is unknown use the full matrix. Validate required checks for each event rather than relying on a skipped workflow.
- Start independent checks in parallel. Keep target failures visible independently. For a failed discovery job, missing job or cancelled required test the final result cannot be successful.
- Distinguish reusable dependency caches from versioned artifacts. Separate compiled caches by target, runner, toolchain, flags, profile and dependency lock. Check a cold run as well as a warm run. Keep untrusted PRs away from signing or release credentials.
- Measure queue, dependency restore, compilation, tests and packaging independently. Optimise the longest dependency chain before dropping coverage. Cancel superseded PR runs only.

Exercise a Markdown edit, a Markdown plus Rust edit, a shared theme change, a failing ARM build and a failed change detector. Report expected jobs, actual status, artifact provenance and checks that still require devices. Separate estimated times from measured runs.

## Sources

Course basis (PDF page numbers where given) — TCD3 CI-CD pp. 2–9, 17–19, 20–36 on pipelines, artifacts, jobs and strategies.

[GitHub · Job matrices](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/run-job-variations) · [Cargo · Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
