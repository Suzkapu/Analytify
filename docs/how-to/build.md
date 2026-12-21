# Build and GitHub Actions plan

Aim for quick feedback on a small change and full coverage before release. These jobs and timing targets are planned. Record actual commands and timings once verified.

## Decide what needs to run

Start one change check for each pull request and push. Compare the changed paths with the base revision. Run independent jobs in parallel once their inputs are known.

| Change or event | Planned checks |
| --- | --- |
| Documentation only | Markdown links, anchors and release references. Skip Rust builds. |
| Code push or feature PR | Formatting, Clippy, unit and integration tests, Linux x86-64 and web builds, plus affected targets. |
| Shared client, core, UI, workspace, lockfile, toolchain or workflow change | Include every affected platform. Use the full matrix when the impact is unclear. |
| Code on development | Full matrix, smoke tests and installable test packages where available. |
| Code PR targeting main | Full matrix and system tests including update and recovery. |
| Release candidate or release tag | Full matrix, system tests and optimised versioned artifacts for the release checks. |

Include documentation checks in mixed changes. Build the server independently when affected and in every full run. Use the [platform table](../reference/platform-support.md) for matrix targets. Run Apple builds on macOS runners. Record any unavailable target as unverified.

## Keep the checks fast

- Reuse the same jobs across PRs, development and releases. Keep platform jobs independent so one failure still leaves results for other targets.
- Cache Cargo downloads separately from compiled dependencies. Separate compiled caches by runner OS, architecture, target, toolchain, profile, feature selection and lockfile. A cache miss must still produce a clean build.
- Cancel superseded PR runs for the same PR. Keep release and deployment runs outside that cancellation group.
- Keep signing credentials out of PR jobs. Use isolated release builds and keep artifacts traceable to their commit.
- Always run a final status check. Verify that every expected job succeeded. Accept skips only when the change check excluded that job. A cancelled or missing required job cannot count as success.

## Measure before tuning

Measure from job start to completion and report runner queue time separately. Compare cold and warm runs after changes to the workspace or pipeline.

| Warm run | Initial target |
| --- | ---: |
| Documentation | under 1 minute |
| Formatting and first test results | under 2 minutes |
| Typical feature PR | under 5 minutes |
| Full platform checks | under 15 minutes |
| Release including packaging | under 30 minutes |

If a target is missed, inspect queue time, cache hits and the longest dependent jobs before changing the test coverage.
