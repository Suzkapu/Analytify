---
name: analytify-testing
description: "Plan, write or review Analytify unit, integration, UI, regression, mutation and system tests using TCD3 test design and Rust conventions."
---

# Test design and TDD

Start with [the project plan](../../../docs/how-to/test.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

1. State the observable requirement and what a failure would cost. For an incident separate the reported symptom, reproduced failure, suspected fault and confirmed cause. Do not copy the current implementation into the expected result.
2. Partition inputs into meaningful classes. Check just below, at and above each boundary. Add missing, empty, duplicate, interrupted or concurrent input only where it changes behaviour.
3. Pick the lowest level that can expose the failure. Use units for rules, integrations for real boundaries, UI tests for rendered state and a few system paths for complete journeys. A mocked adapter cannot verify a database policy.
4. For a requested code change write the smallest failing test first, confirm why it fails, make it pass and refactor while green. For planning or review provide test cases without modifying production code.
5. Give each test an independent setup and a descriptive name. Follow Arrange → Act → Assert. Prefer one focused assertion. Keep unrelated behaviours separate. Keep examples readable even if setup repeats. Control time, account, locale, data and cleanup.
6. Run the exact case alone, then its suite with normal parallelism when available. Verify the runner selected the intended test. Report pass, failure, skipped, blocked and unrun separately.

## Complete workflow coverage

Use the [scenario matrix](../../../docs/how-to/test.md#replay-every-workflow). Give every flow a stable ID, fixture, reset and observable outcome. Enumerate the complete finite set of reachable combinations per flow and test rejected transitions separately. Include role, permission, platform, connectivity, missing data and cross-feature state. Explain exclusions. Check Back, cancellation, retry, restart and account changes.

Every push needs all unit tests. Reconcile the cases required for the [release stage](../../../docs/how-to/build.md#required-results-by-release-stage) against actual results. From 0.1.0 every release, including patches, needs all unit, integration and system cases. Split by measured runtime using isolated fixtures. A small PR sample or manual rerun of one suite cannot establish complete coverage.

## Worked case

| Layer | Given and action | Observable result |
| --- | --- | --- |
| Unit | Compare zero, one and two complete dates | Only two distinct dates enable comparison |
| Unit | Compare earlier #18 with current #6 | Show up 12, even if a filter leaves one result |
| Integration | Fail on page two of a refresh | Keep the prior complete snapshot |
| UI | Close the details after filtering | Search, focus and original rank survive |
| System | Restore on a second device with sync off | No personal data transfers |

Example name: `compare_with_missing_snapshot_does_not_mark_every_song_new`. For a test plan return precondition, action, expected evidence and test level. For a failure include the smallest reproduction and the exact check that would catch recurrence.

## Mutation testing

Follow the [mutation plan](../../../docs/how-to/test.md#mutation-testing). Run a clean baseline, inject one fault in an isolated copy and identify the assertion that catches it. Try reversed rank changes, early sync acknowledgement, incorrect expiry or collapsed repeated plays. Investigate survivors and add a focused failing test before the next change. Separate equivalent, invalid, timed-out and untested cases. Never publish a mutated build. Include compatibility and rollback cases for changed contracts.

## Sources

Course basis (PDF page numbers where given) — TCD3 Unit Testing pp. 3–10, 17–24, 36–37 and Unittesting notes. Test Doubles pp. 22–24. SYP UE 2.4 pp. 2–3 on acceptance cases.

[Rust Book · Test organisation](https://doc.rust-lang.org/book/ch11-03-test-organization.html) · [Practical test pyramid](https://martinfowler.com/articles/practical-test-pyramid.html)
