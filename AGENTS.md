# Agent instructions

- Do not approve a PR to main.
- Only push when the user explicitly asks for it.
- Commit completed work using conventional commit messages.
- Do not add passwords or keys to Git.
- Everything needs to be saved to GitHub, but pushing requires explicit user instruction.
- Workflows should be able to run in parallel for fast testing and deployment.
- Every addition or change to the tech stack needs explicit user approval.
- The project is still being planned. Do not present planned features as implemented.
- Documentation changes must be approved by the developers. Do not add approval labels to documentation.
- Do not include the user’s personal information or personal relationships in documentation or other project files.

## Code Review Rules

For every automatic or requested review of a pull request. Review the change itself, name file and line, and describe the input that goes wrong. Leave style to the automatic checks. A review never counts as the maintainer's approval.

Report these as serious:

- Behaviour that changed without a test that would fail if the change were undone. A fix needs a test that shows the bug.
- Saved rankings or plays that could be lost, doubled, mixed between accounts or changed without a trace. Two plays of the same song are two entries.
- A rule inside a screen, a page that depends on another page, or Spotify details outside `crates/spotify`. Rules belong in plain functions with tests next to them.
- A test, check or lint that was removed, skipped or loosened to get a green result. This includes new entries in `deny.toml`, `typos.toml` and `.cargo/mutants.toml` without a good reason.
- Tokens, keys, server details, personal data or real listening data in code, tests, logs or messages.
- A workflow that gives strangers' code access to secrets or write rights, or a new way to publish.
- A new library, tool or service that is missing from `docs/reference/tech-stack.md` or was not approved.
- Text that exists in only one language, or a control that can't be reached with the keyboard or has no name for a screen reader.
