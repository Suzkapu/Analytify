# Contributing to Analytify

Analytify is in planning. These are the intended working agreements. Check the actual rulesets and installed checks before relying on enforcement. Start with the [project plan](docs/explanation/project-plan.md).

## From an issue to a release

1. Open a bug or feature form. Use synthetic examples. Report security issues through the [security policy](SECURITY.md). Leave tokens, personal listening records, pairing codes and database exports out of GitHub.
2. Triage by area, platform, impact and milestone. Separate provider outages from server errors, local persistence, transfer and automatic collection. Document what still works offline.
3. Give each milestone an outcome. Split larger work into parent issues and independently testable sub-issues. Use [Blocked by and Blocking](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/creating-issue-dependencies) for real prerequisites and cross-references for related work. Check for cycles. A written reference alone does not set a dependency.
4. Plan short iterations in the project board. Move work through Backlog → Ready → In progress → Review → Verified → Released. Track blockers separately. During planning pick unblocked slices with acceptance cases. At the daily check revisit blockers. Demo the verified build and carry unfinished slices into the next iteration. A milestone can span several iterations.
5. For example, split resumable sync into a local checkpoint, service replay contract, retry UI and interrupted-transfer test. The checkpoint and service contract can progress in parallel against agreed fixtures. Block the end-to-end proof on both. Link each PR to its slice and the parent.
6. Before closing, record the merged revision, tests, limitations and user-facing result. Track release separately with the shipped version and package evidence. Verify issue state after merging into a non-default branch.

## Branches and commits

Branch from current development. Use `<type>/<issue>-<short-kebab-name>`, for example `feat/123-sync-preview`, `fix/124-retry-transfer` or `test/125-replay-checkpoint`. Use feat, fix, docs, test, refactor, perf, build, ci or chore. Reserve automation namespaces for identified bots. Use `release/<version>` only for isolated preparation if needed. Send fixes through development before promotion.

Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) for commits, PR titles and squash messages, e.g. `fix(sync): preserve repeated plays after retry`. Explain breaking changes with `!` and a `BREAKING CHANGE:` footer including the migration. Keep small commits together when they solve one reviewable issue. Split unrelated changes and independent risks into linked PRs. Work test-first using the [test plan](docs/how-to/test.md). Write project logic, tests and custom automation in Rust. Keep configuration declarative and documentation in UTF-8. Get explicit approval for stack changes and developer review for documentation.

## Merge and push policy

- Open a draft PR to development. Link the issue, describe observable outcomes, alternatives, data effects, evidence and rollback. Resolve dependencies before merging. The maintainer reviews the latest changes and merges after the required checks pass. An independent review is welcome but not required while one person maintains the project. Squash topic PRs only once the PR body and issue preserve the relevant decisions, changelog entry and test results. Include the PR and issue numbers in the squash body. Delete the merged topic branch.
- Promote a reviewed batch via a **development → main** release PR. List included PRs, migrations, fixes, known gaps and rollback in the release notes. Freeze that candidate while checking it. Prefer a merge commit for this recurring PR to preserve ancestry across releases. Squashing a long-lived source can bring old changes back into later PRs. See [GitHub merge behaviour](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/incorporating-changes-from-a-pull-request/about-pull-request-merges). Keep the merge title conventional. Retest the resulting main revision before tagging or distribution. Agents must never approve a PR to main.
- Plan [branch and tag rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets) for development, main and release tags. Require PRs for both branches, current passing checks and resolved conversations. Set the number of required approvals to zero, because GitHub does not let authors approve their own PRs. Block direct and force pushes and deletion. Restrict release tag creation to the release role and prevent moving or deleting published tags. Avoid blanket bypasses. Verify an attempted direct push and an unauthorised tag in a disposable repository.
- Require a trusted base-side check of the source repository and branch for main. A fork named development must fail. Validate the merge method per target and conventional titles. Keep untrusted code out of privileged checks. Confirm names, feature availability and successful check reporting before enforcing rules. Review any exception explicitly.
- Run [checks](docs/how-to/build.md) before merge and [release gates](docs/how-to/release.md) before distribution. A push or merge never authorises a production deployment.

## Versioned UX review

For each visible change keep a record under `docs/reviews/<version>/<issue>.md`. Include screen and scenario IDs, baseline and candidate revisions, synthetic fixture, dimensions, input, palette, background, density, before/after evidence and expected vs observed behaviour. Link the [interaction checks](docs/how-to/interaction-checks.md). Record contrast on actual surfaces, focus return, reduced motion and responsive changes. Identify untested cases and follow-up issues. Keep prior versions intact. Recheck shared components across affected screens.
