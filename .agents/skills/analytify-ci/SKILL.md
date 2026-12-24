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

## Required checks and operator controls

- Start the full unit suite on every push, including docs and tags, without waiting for path detection. Test the actual pushed revision. Check for suppressed events and automation-created commits. Cancel only redundant PR work.
- Require the results for the [release stage](../../../docs/how-to/build.md#required-results-by-release-stage). From 0.1.0 every release, including patches, needs all unit, integration and system cases with cross-feature combinations. Reconcile expected IDs against shard results. Missing, empty or cancelled required suites cannot pass. Preserve stricter checks in the build plan.
- Draw the dependency graph. Run independent jobs concurrently, start each system shard as soon as its own target is ready and prevent contention with isolated fixtures. Compare wall time, queue, setup, cold and warm cache runs and slowest shard. Never trade required coverage for speed.
- Verify every automated repository operation against the [GitHub controls](../../../docs/how-to/github-actions.md). Require a manual entry on the default branch calling the same jobs. Check inputs, least privilege, output and safe retries for scheduled backups, tests and deployment. Use a resource-specific queue for incompatible writes.

## Protect the integration path

Check the [branch policy](../../../CONTRIBUTING.md#merge-and-push-policy) and [additional checks](../../../docs/how-to/build.md#additional-required-checks). Validate the source repository and branch for main. Keep every pushed revision covered. Verify grouped updates, dependency review, API and migration tests, mutation shards after their own baseline, and complete package manifests. Reconcile the final main SHA before publishing. Exercise the manual equivalent and a denied run for each privileged job.

## Sources

Course basis (PDF page numbers where given) — TCD3 CI-CD pp. 2–9, 17–19, 20–36 on pipelines, artifacts, jobs and strategies.

[GitHub · Job matrices](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/run-job-variations) · [Cargo · Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
