# Build and GitHub Actions plan

Get the first failure back quickly. Every push must run the full unit suite for its revision, including documentation changes. These are requirements, and only part of them is built. See [what runs today](github-actions.md#what-runs-today) and the planned manual controls.

## Which checks run?

Apply all matching rows. A narrower check can never replace a required suite. The full matrix covers the platforms in the [current stage](../reference/platform-support.md). Add iOS and macOS when their stage starts.

| Event or change | Required work |
| --- | --- |
| Every branch or tag push | Start all unit tests immediately, including automated pushes and docs-only changes. Test the pushed revision. |
| Documentation change | Check links, anchors and release references. For docs alone skip packaging and extra platform builds. |
| Code push or code PR | Formatting, Clippy, unit and integration tests, Linux x86-64, web and affected platforms. |
| Shared client, core, UI, workspace, lockfile, toolchain or workflow change | Include all affected targets. Use the full matrix when impact is unknown. |
| Code on development | Full matrix, smoke tests and test packages where available. |
| Code PR targeting main | Full matrix and the results for the [release stage](#required-results-by-release-stage). |
| Release candidate or release tag | Full matrix, versioned artifacts and the results for the release stage on the exact revision, including releases started in GitHub. No path exclusions. |

### Required results by release stage

This table decides what a release needs. Other pages refer to it.

| Release | Required before publication |
| --- | --- |
| 0.0.x, roadmap steps 1 to 5 | All unit and integration tests. On each released platform, install the package, sign in and open Stats. For each included feature test the main path, cancellation, offline use and account switch. From step 4 also test an upgrade that keeps local data. |
| 0.0.x, roadmap steps 6 to 9 | Everything above, plus the [checks for sync and collection](test.md#before-010) that the patch includes. Before the first hosted service opens, prove backup, isolated restore, staging and rollback. |
| 0.1.0 and every later release, including patches | Complete unit, integration and system suites with the [workflow combinations](test.md#replay-every-workflow), upgrade and recovery. |

Treat 0.1.0, 0.2.0 and 1.0.0 as full milestones. Compare the intended version to the previous release as well as checking the tag. A version bump in Cargo.toml alone is not a release. Reject inconsistent version, tag and artifact metadata. A manual subset never satisfies a full release check.

Keep the unit job independent of path filters, skip directives, PR cancellation and change detection. Avoid push patterns that suppress events. If automation creates a revision using the repository token, explicitly call the same checks for the new SHA. Reconcile expected branch and tag revisions with actual runs and report missing results. See [GitHub event limits](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows) and [token-triggered events](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow).

## Run independent work in parallel

For a release, the arrows below are dependencies. Jobs on different paths can run together.

```mermaid
flowchart LR
    A[Revision] --> U[Unit shards]
    A --> L[Format, lint and docs]
    A --> I[Integration shards]
    A --> B[Build by target]
    B --> S[System tests per ready target]
    U --> G[Verify required results]
    L --> G
    I --> G
    S --> G
    B --> G
    G --> R[Release decision]
```

- Start unit tests, change detection and known required checks together. On a full run, start builds and integration fixtures immediately. On smaller runs, only jobs whose scope depends on changed paths wait for detection.
- Use separate [platform jobs](../reference/platform-support.md), with macOS runners once Apple builds start. Build the server independently. Start each system shard when its own artifact and fixtures are ready. Avoid a barrier across the whole build matrix.
- Split slow suites by measured test duration. Give each shard isolated accounts, database, ports and time controls. Verify the union of shard manifests against the expected cases. Avoid recompiling the full workspace per tiny shard when setup costs more than the saved time.
- Bound parallel jobs and test threads by runner capacity, memory and service quotas. Use [matrix controls](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/run-job-variations) to collect independent failures without cancelling siblings. Reserve capacity for quick checks.
- Cache Cargo downloads separately from compiled dependencies. Separate compiled caches by runner, target, toolchain, profile, flags, features and lockfile. Test cold runs. Reuse trusted, immutable artifacts for the same SHA, target and configuration. Never reuse test outcomes from another revision.
- Cancel superseded PR-only work for the same PR. A new push to a branch stops its older “Quality” and “App packages” runs, but never its “Checks”, and nothing on `main` or `development`. Never cancel mandatory push tests, backups or releases this way. Serialise conflicting writes per resource, not the entire pipeline. See [GitHub concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency).
- Always aggregate expected results. A failed detector, missing shard, empty required suite, cancellation or unverified required device leaves the gate incomplete. Only allow exclusions declared in the plan for that event.

## Measure speed

Record queue time, setup and cache restore, compile, test, packaging and total wall time separately. Show time to first useful result and the longest dependency chain. Parallel job minutes add up for cost, but elapsed time follows the slowest required path. Compare median and p95 on similar cold and warm runs with sample counts.

| Warm run, excluding queue | Initial target |
| --- | ---: |
| Documentation checks alone | under 1 minute |
| Formatting and first test results | under 2 minutes |
| Typical feature PR | under 5 minutes |
| Full platform checks | under 15 minutes |
| Release including packaging | under 30 minutes |

These are goals, not measurements. For example, independent 4, 6 and 9 minute jobs followed by a 3 minute check take about 12 minutes with enough runners. If capacity is limited, report queue delays. Rebalance slow shards or remove repeated builds before considering any coverage change.

## Additional required checks

- Every PR checks issue links, title and target policy, [dependency changes](dependency-review.md), and API and migration compatibility against the last supported release and current base. Include changes introduced by a merge. Check the actual combined revision. Start independent jobs alongside units. Run changed-rule [mutations](test.md#mutation-testing) after their baseline. Full mutation campaigns run on schedule and for release candidates.
- On development, build test packages for every target on code changes. Run the checks for the release stage on the integrated batch before main, then validate the exact main candidate. Only reuse artifacts with identical source revision, target, toolchain, configuration and checksum. A changed SHA needs its own results.
- Reconcile the package manifest against [platform requirements](../reference/platform-support.md). Start with web/PWA WebAssembly, Android ARM64, Windows x86-64 and Linux x86-64 and ARM64 as AppImage and Debian package. Add ARM64 for Windows by 0.8.0, and the server package once a hosted service exists. Flatpak, iOS and macOS join when their stage starts. Identify version, target, revision, digest, signing status, source, licences and install/upgrade evidence per item. Missing packages or unverified devices block publication only for the targets in the current stage.
- Reject changes that break old requests, responses, sync events, permission defaults, persisted data or migrations without a reviewed transition. Test clean creation, upgrades from supported snapshots and rerunning interrupted migrations. Run previous and current clients against the candidate service and the candidate client against the previous service. Verify both binaries on expanded data and exercise rollback after new writes. Include offline clients returning with queued work. Prefer additive optional fields, tolerant readers and safe defaults. A necessary break needs a migration, deprecation window, minimum version, clear update prompt, preserved local data and an explicit cutover decision. Repeat the checks for every candidate.

## Enable checks in stages

1. While the Rust entry point is empty, check forms, documentation and policy fixtures. Record zero behavioural tests as missing evidence. Trial rules on a disposable target before making them required.
2. With the first feature, register real unit cases and a known failing sample. Verify branch, tag, fork, bot, manual and docs-only events. Compare required job names with reported results. Test the detector failing and a shard disappearing.
3. Add each boundary with its first real integration fixture, previous contract when available and upgrade case. Before the first public build, prove the platform packages and complete end-to-end paths. Use a clean install baseline for the first version.
4. Before enabling a service, rehearse a denied export, corrupt backup, aborted switch and rollback with synthetic accounts. Re-run these checks after changes to permissions, workflow files, dependencies or infrastructure. Review the required matrix, skills and operator controls at each milestone.
