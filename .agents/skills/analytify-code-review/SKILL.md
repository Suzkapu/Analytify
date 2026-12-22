---
name: analytify-code-review
description: "Inspect an Analytify change for correctness, maintainability, coupling, test quality and static analysis findings."
---

# Static analysis and review

Start with [the project plan](../../../docs/how-to/test.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Read the requested diff, changed contract and affected callers. Trace one normal case and one failure across the boundary. Keep inspection findings distinct from executed tests.

- Inspect branching, coupling, duplication and coverage as leads. Find the concrete path that can fail or drift. A high count alone is insufficient reason for a rewrite.
- Check whether a shared helper hides a business distinction. A playlist occurrence and a history play may need different duplicate rules.
- Read existing lint settings before interpreting Clippy results. Identify toolchain, selected packages and targets. Never suppress a warning or add a new gate merely to make a review green.
- Check whether tests would fail if the condition were reversed, a date changed or the same event arrived twice. Executed lines can still have no useful assertion.

Report findings by impact with file and line, triggering input, expected and actual behaviour, and a focused regression case. Separate optional improvements and acknowledge correct handling. If evidence is incomplete, specify the missing check. Keep reviews local unless explicitly asked to publish.

## Check the PR as a lasting record

Use the [contribution guide](../../../CONTRIBUTING.md). Check issue dependencies, branch target, conventional title, acceptance evidence, user impact and recovery. Confirm a squash retains the rationale and limitations. Require the relevant versioned UX review, mutation evidence and compatibility results. Never approve a PR to main.

## Sources

Course basis (PDF page numbers where given) — TCD3 Static Code Analysis pp. 2–8, 13–14. Unit Testing pp. 3, 11–16.

[Rust · Clippy usage](https://doc.rust-lang.org/clippy/usage.html) · [Martin Fowler · Test coverage](https://martinfowler.com/bliki/TestCoverage.html)
