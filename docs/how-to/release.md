# Release plan

Plan for public use from the first patch. A minor version such as 0.1.0 completes a [milestone](../../ROADMAP.md). Patch numbers only count releases and previews. Publish only the targets and features that passed their checks.

## Before publishing

1. Check the version, release notes and changelog against the exact commit. List supported platforms, known limitations and any required account setup.
2. Check the [provider decisions](../explanation/decisions/README.md#which-data-can-we-use) for login, storage, sync and each public feature. Keep the release pending if a required use is unresolved.
3. Require the results for the [release stage](build.md#required-results-by-release-stage), whether started automatically or via [GitHub Actions](github-actions.md). From 0.1.0 that means the complete unit, integration and system suites, including patches. Run the [build matrix](build.md) and [release tests](test.md). Test fresh installation and upgrades from the previous public version when one exists. Record device results separately from build results.
4. Produce separate versioned packages for the client platforms, PWA and server. Restrict signing credentials to the jobs that need them. Check the signed packages before distribution.
5. Once a hosted service exists, exercise the exact candidate artifacts in staging. Before that, install the exact packages on clean devices. Keep the previous versions and confirm that the recovery path works with the new data format.
6. Check the [licence inventory](../reference/third-party-notices.md), public source offer, current provider rules and [first-visit evidence](../reference/privacy.md#first-visit-without-a-blanket-cookie-banner).
7. Publish only after a separate release decision. A merge alone must never deploy production.

## Deploy and recover

Deploy the PWA through Caddy and the server through its own systemd service. Allow independent deployments in parallel when the old and new clients and server are compatible. Otherwise deploy the backwards-compatible server first. Reuse the tested artifacts.

Check login, refresh, sync backlog and the last successful scheduled jobs. If a release breaks an existing flow, pause the rollout and restore the affected artifact. Use the [recovery procedure](backup-and-recovery.md) before reverting any incompatible data change. Keep local features available during service outages.

Follow the [PR and promotion policy](../../CONTRIBUTING.md#merge-and-push-policy). Check each issue against the changelog and squash summary. Require the [complete package manifest and compatibility matrix](build.md#additional-required-checks), current dependency review, mutation evidence and applicable versioned UX review. For hosted services rehearse [one-way staging and the production switch](server-operations.md) with the verified candidate. Require [fresh restore evidence](backup-and-recovery.md#verify-every-backup-automatically) before every production deployment.
