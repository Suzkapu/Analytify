# Analytify

This is the information for people who work on Analytify. The [README](../README.md) explains what the app does today. Many pages here describe plans. Start with [what you can do with your music](explanation/product-overview.md).

- [Startup, logo and login](reference/startup.md) covers the four motion previews, session checks and where each sign-in path leads.
- [First time using Analytify](tutorials/getting-started.md) walks through connecting Spotify and comparing your first two rankings.
- [Screens and navigation](reference/screens.md) maps the first login, mobile bottom bar, desktop top bar, settings and feature screens.
- [Features](reference/features.md) covers the pages, what happens when you click something and what you can do next.
- [Why these flows?](explanation/decisions/README.md) explains the choices around login, comparisons, sharing and weekly picks.
- [Song League](reference/song-league.md) explains what counts as a discovery and where the points come from.
- [Design](explanation/design.md) explains the shared layout, glass and theme roles. Use the [interaction checks](how-to/interaction-checks.md) to review both sizes. The [Figma review](how-to/figma-review.md) records the earlier prototype.
- [Privacy](reference/privacy.md) and [notifications](reference/notifications.md) cover what you choose to share and which device receives updates.
- [Walk through the features](how-to/test.md#feature-walkthroughs) when reviewing a design or testing the app.

## Project

[Install Analytify](how-to/install.md) · [Changelog](../CHANGELOG.md) · [Run Analytify on your computer](how-to/development-setup.md) · [Run the server of the Song League](how-to/song-league-server.md) · [Run the server for sync and collecting](how-to/sync-server.md) · [Issues, branches and reviews](../CONTRIBUTING.md) · [Dependency updates and free tools](how-to/dependency-review.md) · [Mutation tests](how-to/test.md#mutation-testing) · [Staging and live rollout](how-to/server-operations.md)

Start with the [project plan](explanation/project-plan.md) and [client and service contracts](reference/api.md). The [data model](reference/data-model.md) lists the records for Stats and History. Follow the [version milestones](../ROADMAP.md). See [build checks](how-to/build.md), [testing](how-to/test.md) and [releases](how-to/release.md) for how a patch reaches users.

[Platforms](reference/platform-support.md) · [Architecture](explanation/architecture.md) · [Tech stack](reference/tech-stack.md) · [Backend](explanation/backend.md) · [Server operations](how-to/server-operations.md) · [Backup and recovery](how-to/backup-and-recovery.md)

[Run operations from GitHub](how-to/github-actions.md) · [Workflow combinations](how-to/test.md#replay-every-workflow) · [Third-party notices](reference/third-party-notices.md)

## Which skill fits the task?

The [project skills](../.agents/skills/) combine course material with external references. Pick the ones that help with the current question. Each skill links to its project context and gives an example. Use the names below to request a specific review.

| What do we need to decide or check? | Skills |
| --- | --- |
| Who needs the feature and when is it done? | [$analytify-requirements](../.agents/skills/analytify-requirements/SKILL.md) |
| Can people complete the task and understand the result? | [$analytify-usability](../.agents/skills/analytify-usability/SKILL.md) |
| How should it look, resize and respond in Figma? | [$analytify-visual-design](../.agents/skills/analytify-visual-design/SKILL.md), [$analytify-prototype](../.agents/skills/analytify-prototype/SKILL.md) |
| Does it work with a keyboard, touch and a screen reader? | [$analytify-accessibility](../.agents/skills/analytify-accessibility/SKILL.md) |
| Is the ranking, percentage or chart meaningful? | [$analytify-statistics](../.agents/skills/analytify-statistics/SKILL.md) |
| Who owns the state and what survives a retry? | [$analytify-rust-architecture](../.agents/skills/analytify-rust-architecture/SKILL.md), [$analytify-sync](../.agents/skills/analytify-sync/SKILL.md) |
| Does the feature meet Spotify, EU and Austrian requirements? | [$analytify-legal](../.agents/skills/analytify-legal/SKILL.md) |
| Can we ship the dependency and keep optional storage off? | [$analytify-foss](../.agents/skills/analytify-foss/SKILL.md) |
| Who can see data after a permission changes? | [$analytify-privacy](../.agents/skills/analytify-privacy/SKILL.md) |
| Which tests catch a regression and what should they isolate? | [$analytify-testing](../.agents/skills/analytify-testing/SKILL.md), [$analytify-test-doubles](../.agents/skills/analytify-test-doubles/SKILL.md) |
| Which changes are risky and which checks need to run? | [$analytify-code-review](../.agents/skills/analytify-code-review/SKILL.md), [$analytify-ci](../.agents/skills/analytify-ci/SKILL.md) |
| Can we update and recover safely? | [$analytify-release](../.agents/skills/analytify-release/SKILL.md) |

For a new Stats comparison, define what “up 12” means, sketch the two dates and check that the change makes sense without colour. Test a missing date before testing two complete rankings. Record what you observed, what remains unverified and the next check.

## Text encoding

Use UTF-8 for all project text, including source code, documentation, configuration, translations, database text, API payloads, logs, imports and exports. Set editors and tools to UTF-8. Check that text such as “Hörverlauf”, “東京” and “🎧” survives saving, syncing and exporting.
