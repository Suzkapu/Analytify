# Dependency updates and review

Researched 22 December 2026. The checks for licences, security problems, spelling, links and test strength run on every push, see [what runs today](github-actions.md#what-runs-today). Dependabot is configured in `.github/dependabot.yml` for Cargo and GitHub Actions. The rest of this page is the policy for reviewing updates.

## Keep the queue small

Use [Dependabot](https://docs.github.com/en/code-security/getting-started/github-security-features) for alerts, security fixes and scheduled version PRs. Configure [groups](https://docs.github.com/en/code-security/dependabot/working-with-dependabot/dependabot-options-reference) separately for each ecosystem. The current configuration has one group for Dioxus, one for other libraries and one for actions. These are the goals for refining it.

| Updates | Grouping and timing |
| --- | --- |
| Cargo | Weekly related patch and minor updates by feature or runtime family. Separate development tools. Review major changes individually. |
| GitHub Actions | Weekly compatible updates by publisher and trust boundary. Keep signing and deployment changes separate. |
| Security | Triage alerts immediately. Expedite fixes outside the weekly batch. Group only tightly related fixes with the same urgency and recovery path. |

Target routine updates at development. Security updates use the default branch. If that is main, recreate the fix on a topic branch from development, link the original alert, run checks and promote promptly through the release PR. Verify the default branch actually contains the fix before resolving the alert. Test security and version paths independently. Never auto-merge a batch. Split failing groups to isolate regressions. Use the same review for manual and bot changes.

Review the resolved lockfile diff for every target, including optional and transitive dependencies. Check source, maintainership changes, build scripts, enabled features, advisories, licence obligations and the [notice inventory](../reference/third-party-notices.md). Compare dependency graph coverage with the lockfile. Treat missing data as an unresolved check. Recheck unchanged dependencies on a schedule. Pin third-party actions to reviewed full commit hashes. Use read-only permissions by default, isolated untrusted runs and no production secrets. See [GitHub secure use](https://docs.github.com/en/actions/reference/security/secure-use).

## Free options and limits

For public repositories [standard GitHub-hosted runners](https://docs.github.com/en/billing/concepts/product-billing/github-actions) are free under the documented terms. Larger runners, other hosting, storage and distribution can cost money. A free hosted service and a FOSS tool have different licence and operational boundaries.

| Option | Role and recommendation |
| --- | --- |
| [Dependabot Core](https://github.com/dependabot/dependabot-core) | MIT core. Use the native GitHub bot as the single update writer. GitHub hosting remains external. |
| [Dependency Review](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/about-dependency-review) and [review action](https://github.com/actions/dependency-review-action) | Available for public GitHub.com repositories. Use the PR dependency diff and automated checks. The action is MIT licensed. Check private plan eligibility separately. |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | Rust, MIT or Apache-2.0. In use for advisory, source, ban and licence checks across the resolved graph. The rules and exceptions are in `deny.toml`. |
| [cargo-mutants](https://github.com/sourcefrog/cargo-mutants) | Rust, MIT. In use. Every push tests the base crates and the changed rules. A weekly report covers the whole project. |
| [lychee](https://github.com/lycheeverse/lychee) and [typos](https://github.com/crate-ci/typos) | Rust, MIT or Apache-2.0. In use for links inside the repository and English spelling. German text is left out. Checks of outside links are not set up. |
| [Renovate](https://github.com/renovatebot/renovate) | AGPL-3.0 self-hosted alternative if grouping needs grow. Running it adds operating costs and a separate runtime. Avoid opening duplicate update PRs. |

These tools require no paid software licence for the proposed open-source use. Recheck the exact selected revision and dependencies before adoption. Keep custom checks in Rust. Review any new tool or service explicitly before adding it. Provide manual [GitHub controls](github-actions.md) for scans and use the native Dependabot update check or PR controls for bot actions.
