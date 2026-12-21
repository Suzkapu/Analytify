# Testing requirements

These are planned checks. See the [build plan](build.md) for when each job runs.

- Use test-driven development: write tests before production code.
- Cover the successful flow, cancellation, missing data and recovery for each feature.
- Use `cargo test` and use `dioxus-test` for some GUI tests.

- Use GitHub Actions to run tests and build public-project releases, including Apple builds on macOS runners. Apple signing and distribution still need setup.
- Choose a browser automation tool for Chrome, Firefox, and Safari-related coverage.
- Test keyboard, screen reader, and touch accessibility. The testing tools are not chosen yet.
- Test notification permission denial and revocation, token rotation, duplicate delivery, offline devices, notification clicks, and multiple devices.
- Plan and test Android and iOS packages, Windows and macOS builds, and Linux AppImage and Flatpak builds for the required architectures.

## Test layers

- **Unit tests:** run on every code build.
- **Integration tests:** run on every code push.
- **System tests:** run on code PRs targeting main and on release candidates.

## Before 0.1.0

Use two devices, two sample accounts and a controllable clock. Run the same collection twice to catch duplicates. Record live provider and device checks separately from tests with sample data.

| Check | Expected result |
| --- | --- |
| Sign in, restart, sign out and reconnect | Enter the client ID once. A cancelled login or an expired session never exposes another account’s data. |
| Disconnect the Analytify server | The client can still refresh directly from Spotify. With no network, only permitted saved data is shown with its date. |
| Save zero, one and two rankings for the same period | Show the current list when available. Offer comparison only with two distinct dates. A missing date never counts as a new entry. |
| Enable sync on a second device and interrupt the first transfer | Retry to get the same ranks and plays on both devices. Keep separate listens of the same track. |
| Delete a synced entry while one device is offline | Reconnecting the older device keeps the entry deleted. |
| Enable collection with sync off, close the app and restart the worker mid-run | Retrieve the result once on reopening. Unrelated local data stays on the device. |
| Disable collection with sync on, then revoke access during a retry | No new scheduled requests run. Sync of other permitted data remains independent. |
| Upgrade an earlier patch and rehearse a restore | Compare account ownership, dates, ranks and individual plays using the [recovery plan](backup-and-recovery.md). |

## Before each later milestone

Repeat earlier checks affected by the change. Use the [roadmap](../../ROADMAP.md) to select the relevant walkthroughs below. For 0.8.0 record performance on every target, for 0.9.0 rehearse the [release and rollback](release.md), and for 1.0.0 repeat the full matrix with the release artifacts.

## Feature walkthroughs

These are planned checks. Use sample accounts and music.

| Who is trying to do what? | Try it | What should happen? |
| --- | --- | --- |
| First visit on a phone | Skip the theme preview, cancel Spotify login and try again. | Reach Stats without registering for sync. One saved ranking has no movement indicators. |
| Returning listener | Follow the [two dates example](../tutorials/getting-started.md), change theme and go back. | Keep the search, rank, dates, scroll position and focus. A missing comparison never makes every song new. |
| Someone looking for a song | Play it twice, refresh History and search by artist in lower case. | Find both plays once each. Keep an offline gap visible. |
| Collector with a large library | Open a playlist with over 5,000 songs. Switch tabs while loading. Disable features on an expanded artist. | Keep progress and update both the count and songs. No cut-off at 5,000. |
| Two people comparing favourites | Switch from common songs to all songs after one person confirms. Interrupt one Spotify copy. | Require fresh consent before showing additional songs. Retry only the failed copy. |
| Recipient of a private playlist | Save a copy, revoke access as the owner and reopen the invitation. | The link no longer works. Updates stop and the Spotify copy remains. |
| League member | Submit on Thursday and again on Friday across a clock change. Replay the same daily result. | Use league-local dates. Score each pick from the following day. Count each result once. |
| Someone switching accounts | Start a refresh, sign out, then open a different account. | No old results or notifications appear in the new account. |
| Administrator | Retry a failed job after the owner stopped sharing. Try the same action as a regular user. | The job stays stopped. The regular user has no administrative access. |
