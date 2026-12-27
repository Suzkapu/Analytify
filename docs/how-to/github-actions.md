# Run from GitHub

## What runs today

| Workflow | When | What it does |
| --- | --- | --- |
| Checks | Every push | Unit tests, formatting, Clippy and the web build |
| Quality | Every push, Mondays | Licences and known security problems, spelling and links, whether a test notices when a rule or a page is broken, and whether a line was added that no test runs |
| App packages | Pushes with code changes | Linux and Android apps. Publishes them from `main`. |
| Test strength | Saturdays | Breaks every rule in the project once and lists what no test noticed. Only a report. |
| Publish website | Pushes to `main` | Runs Checks and Quality, publishes the website and opens every page. Goes back to the previous version if one fails |
| Song League | By hand | Runs Checks and Quality, then installs or updates the [Song League](song-league-server.md#install-or-update-it) on the server |
| Sync server | By hand | Runs Checks and Quality, then installs or updates the [server for sync and collecting](sync-server.md) next to the website |
| Old data | By hand | Copies the plays and lists of the previous Analytify to that server. It only reads the old database |

GitHub only runs the weekly ones, the updates from Dependabot and manual starts once the files are on `main`. Pull requests from forks start nothing. Read the change first, then bring it into a branch of this repository.

### When Quality fails

| Job | What to do |
| --- | --- |
| Licences and security | Read the named library and reason. Update or replace it. An exception in `deny.toml` needs a reason and the maintainer's approval. |
| Spelling and links | Correct the text. Put a real word or name that is unknown into `typos.toml`. |
| No new line without a test | The log names a file and its lines that no test runs. Test them, see [how](test.md#test-a-page-by-using-it). If a file was renamed, rename it in `tools/coverage/gaps.txt` too. |
| Every rule tested, Changed rules tested | The log names a line and a change such as `replace > with >=` that no test noticed. Add a test that fails with it. If the change makes no difference, simplify the code, or exclude it in `.cargo/mutants.toml` with a reason. |
| Import of old data | The export query or the conversion in `crates/legacy` no longer fits the old tables. The job runs both on invented data in a real PostgreSQL. |
| Quality gate | Only sums up the others. Require this one in the branch protection, together with Unit tests, Format and lint, and Web build. |

Run the same checks on your computer with `cargo deny check`, `typos` and `cargo mutants --package analytify-core`. The versions are in `tools/install-checks.sh`. The rules for the workflow files themselves are tests in `tools/rules`.

## Planned operator interface

Every automated repository operation must also have a **Run workflow** entry in GitHub Actions. Operators should never need a shell or a dummy commit to start a new run.

## Start a run

1. Open the repository, select **Actions**, choose the operation and select **Run workflow**.
2. Select the workflow branch and fill in the form. Show the resolved commit, environment, operation and side effects before any privileged step.
3. Start the run. Follow parallel jobs in the graph and open the summary for results, failed cases, timing, safe artifact links and recovery instructions.
4. Retry a failed job only when the inputs still match and retrying is safe. Use a new run to change the scope or target.

Each operator entry must use `workflow_dispatch` and be present on the default branch. GitHub requires repository write access for manual runs. Use [GitHub’s manual run instructions](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/manually-run-a-workflow) and [protected environments](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments). An Analytify account alone grants no repository access.

## Controls to provide

| Run workflow | Manual choices | Expected result |
| --- | --- | --- |
| Checks | PR policy, docs, format, lint, legal and licence evidence, or all | Findings and unresolved human review items |
| Dependency review | PR diff or current full inventory | Advisory, licence, source and coverage report |
| Mutation tests | Changed modules or full campaign, revision | Caught and surviving faults with test evidence |
| Compatibility | Baseline and candidate | API, database, offline replay and rollback results |
| Refresh test data | Approved export profile | Sanitised staging snapshot, timestamp and expiry |
| Test release | Current production or candidate digest, test snapshot | Isolated staging results with live side effects blocked |
| Tests | Unit, integration, system, UI, smoke or all. Choose target and optional scenario ID | Expected and executed cases, failures, exclusions and timings |
| Build and package | Client, server, PWA or all. Choose platform, architecture and profile | Versioned artifacts and checksums |
| Database backup | Staging or production, configured database | Encrypted backup reference, timestamp and automatic isolated restore outcome |
| Verify restore | Backup reference and isolated test destination | Restore and data reconciliation report |
| Release | Candidate version, trusted commit and prepare or publish | Full checks, signed packages where required, publication only after a release decision |
| Deploy | Staging or production, PWA, backend or both, verified artifact version | Pre-deploy backup and restore gate, switched version, drain status and smoke checks |
| Health check | Environment and service | Health, failed jobs, collection lag and last good backup |
| Roll back | Environment, service and known good artifact | Previous service version and recovery checks |

Use the same reusable jobs for scheduled, push, release and manual paths. Give each new automation a manual equivalent and document its inputs, permissions, result and retry behaviour here. Group related checks in one form where each remains selectable. App background jobs stay subject to individual consent. A repository control must never turn on personal collection.

## Guardrails and acceptance

- Default to staging and read-only checks. Use predefined choices and validated references. Never accept shell commands, credentials, database URLs, private user data or arbitrary upload destinations in a form.
- Production requires trusted workflow code, protected refs, scoped environment secrets and an explicit deployment decision. Keep untrusted PRs out of signing and production. A manual run cannot weaken release checks.
- Allow unrelated tests, builds and backups to overlap. Queue conflicting operations against the same target without silently dropping requests. Show waiting, failure and retry status. Disable destructive production restores in the routine verification form.
- For each row, test a new run from the UI with no prior automatic run, a denied request, a failure and a safe retry. Compare automatic and manual results on identical inputs. Record missing buttons or inaccessible controls as failures.
