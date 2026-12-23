# Agent instructions

## Before you change anything

- `main` is the live website. Every push or merge to `main` publishes it. Never push to `main`, and never start work from it.
- Run `git fetch origin development` and branch from `origin/development`. Open a draft PR into `development`. If your checkout only has `main`, you are looking at released code and may miss newer work.
- Do not merge #197 and do not bring `old/webapp` into `main`. Both would publish the previous app over the current website.
- Pick up work from the [open issues](https://github.com/Suzkapu/Analytify/issues/229). Leave issues labelled `in progress`, `blocked` or `maintainer only` alone unless the user asks for them. Check the open PRs for the same work first.
- The current app is the Rust workspace in `apps/` and `crates/`. See the [setup guide](docs/how-to/development-setup.md) for commands and where to change what.
- This repository is public. Keep server details, account data and real listening data out of code, issues and PRs. Do not put real Spotify content into AI tools. Use invented data.

## Rules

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
