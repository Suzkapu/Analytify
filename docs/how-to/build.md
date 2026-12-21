# Build and GitHub Actions plan

Get the first failure back quickly. Every push must run the full unit suite for its revision, including documentation changes. These are requirements for future workflows. See [Run from GitHub](github-actions.md) for the planned manual controls.

## Which checks run?

Apply all matching rows. A narrower check can never replace a required suite.

| Event or change | Required work |
| --- | --- |
| Every branch or tag push | Start all unit tests immediately, including automated pushes and docs-only changes. Test the pushed revision. |
| Documentation change | Check links, anchors and release references. For docs alone skip packaging and extra platform builds. |
| Code push or code PR | Formatting, Clippy, unit and integration tests, Linux x86-64, web and affected platforms. |
| Shared client, core, UI, workspace, lockfile, toolchain or workflow change | Include all affected targets. Use the full matrix when impact is unknown. |
| Code on development | Full matrix, smoke tests and test packages where available. |
| Code PR targeting main | Full matrix and system tests including update and recovery. |
| Release candidate or release tag, including patches | Full matrix, all unit, integration and system tests, versioned artifacts. |
| Every minor or major release | Require complete results for all three suites on the exact revision before publication, including releases started in GitHub. No path exclusions. |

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
- Use separate [platform jobs](../reference/platform-support.md), including macOS runners for Apple builds. Build the server independently. Start each system shard when its own artifact and fixtures are ready. Avoid a barrier across the whole build matrix.
- Split slow suites by measured test duration. Give each shard isolated accounts, database, ports and time controls. Verify the union of shard manifests against the expected cases. Avoid recompiling the full workspace per tiny shard when setup costs more than the saved time.
- Bound parallel jobs and test threads by runner capacity, memory and service quotas. Use [matrix controls](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/run-job-variations) to collect independent failures without cancelling siblings. Reserve capacity for quick checks.
- Cache Cargo downloads separately from compiled dependencies. Separate compiled caches by runner, target, toolchain, profile, flags, features and lockfile. Test cold runs. Reuse trusted, immutable artifacts for the same SHA, target and configuration. Never reuse test outcomes from another revision.
- Cancel superseded PR-only work for the same PR. Never cancel mandatory push tests, backups or releases this way. Serialise conflicting writes per resource, not the entire pipeline. See [GitHub concurrency](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency).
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
