# Release plan

## Release the current website and apps

These steps apply today. The servers are updated [separately](sync-server.md). The plan below is not built yet.

1. Check that every check on the last `development` commit is green, including the emulator test in "App packages". Merge `main` into `development` first if `main` has a change that is missing there.
2. Open a pull request from `development` to `main` and list what is new. Merge it with a merge commit, not squashed.
3. Two workflows start. "Publish website" runs all checks again and puts the previous version back if the new one does not answer. Then it opens every page of the published website in Chrome, in phone and desktop size, and also goes back if a page fails. "App packages" signs the Android app and creates the tag and the prerelease. Its run number is the version, so nothing has to be raised.
4. Compare the commit in <https://analytify.dynv6.net/version.json> with `main`. Look at the website yourself, because the automatic check sees errors but not whether it looks right. "Check the published files" in "App packages" downloads the APK, the AppImages, the Debian packages and the Windows installer again and compares their checksums. It fails if one of them is missing.
5. If something is broken, revert the merge on `main` with a pull request (`git revert -m 1 <merge commit>`). That publishes the website and the apps again. Running an old deployment again does not work. Before the next release, merge `main` into `development` and revert the revert there. Otherwise the changes stay missing.
   A revert does not remove `offline-worker.js` from browsers that already have it. If the worker itself is broken, publish one at the same address that removes itself, as `ngsw-worker.js` does for the previous app.

Never replace the Android signing key. Phones would refuse every update, so `deploy/sign-android.sh` only accepts the key of the earlier releases.

These previews don't need the device tests that the table of [release stages](build.md#required-results-by-release-stage) asks for. The release notes say what was not tested on a real device.

## Release a milestone

Plan for public use from the first patch. Previews count up the last part of the version. The [milestones](../../ROADMAP.md) have no fixed version, so the release notes name the steps that a version completes. Publish only the targets and features that passed their checks.

## Before publishing

1. Check the version, release notes and changelog against the exact commit. List supported platforms, known limitations and any required account setup.
2. Check the [provider decisions](../explanation/decisions/README.md#which-data-can-we-use) for login, storage, sync and each public feature. Keep the release pending if a required use is unresolved.
3. Require the results for the [release stage](build.md#required-results-by-release-stage), whether started automatically or via [GitHub Actions](github-actions.md). From 0.1.0 that means the complete unit, integration and system suites, including patches. Run the [build matrix](build.md) and [release tests](test.md). Test fresh installation and upgrades from the previous public version when one exists. Record device results separately from build results.
4. Produce separate versioned packages for the client platforms, PWA and server. Restrict signing credentials to the jobs that need them. Check the signed packages before distribution.
5. Once a hosted service exists, exercise the exact candidate artifacts in staging. Before that, install the exact packages on clean devices. Keep the previous versions and confirm that the recovery path works with the new data format.
6. Check the [licence inventory](../reference/third-party-notices.md), public source offer, current provider rules and [first-visit evidence](../reference/privacy.md#first-visit-without-a-blanket-cookie-banner).
7. For services and saved data, publish only after a separate release decision. The website and the apps follow the [release rules](../../AGENTS.md#releases).

## Deploy and recover

Deploy the PWA through Caddy and the server through its own systemd service. Allow independent deployments in parallel when the old and new clients and server are compatible. Otherwise deploy the backwards-compatible server first. Reuse the tested artifacts.

Check login, refresh, sync backlog and the last successful scheduled jobs. If a release breaks an existing flow, pause the rollout and restore the affected artifact. Use the [recovery procedure](backup-and-recovery.md) before reverting any incompatible data change. Keep local features available during service outages.

Follow the [PR and promotion policy](../../CONTRIBUTING.md#merge-and-push-policy). Check each issue against the changelog and squash summary. Require the [complete package manifest and compatibility matrix](build.md#additional-required-checks), current dependency review, mutation evidence and applicable versioned UX review. For hosted services rehearse [one-way staging and the production switch](server-operations.md) with the verified candidate. Require [fresh restore evidence](backup-and-recovery.md#verify-every-backup-automatically) before every production deployment.
