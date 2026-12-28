# Testing requirements

These are planned checks. See the [build plan](build.md) for when each job runs.

- For each behaviour, write a test and see it fail for the expected reason. Make the smallest change that passes, refactor with the suite green and repeat.
- Cover the successful flow, cancellation, missing data and recovery for each feature.
- Use `cargo test` for project tests. Test pages with [`crates/stage`](#test-a-page-by-using-it).

- Use GitHub Actions to run tests and build public-project releases, starting with Windows, Linux, web and Android. Apple builds on macOS runners, signing and distribution follow later.
- Choose a browser automation tool for Chrome, Firefox, and Safari-related coverage.
- Test keyboard, screen reader, and touch accessibility. The testing tools are not chosen yet.
- Test notification permission denial and revocation, token rotation, duplicate delivery, offline devices, notification clicks, and multiple devices.
- Test the packages planned for the [current platform stage](../reference/platform-support.md).

## Test layers

- **Unit tests:** run in parallel on every push, including documentation and tags.
- **Integration tests:** run on every code push and in full for every release candidate and release.
- **System tests:** run the cases required for the [release stage](build.md#required-results-by-release-stage). From 0.1.0 every release needs the complete suite, including patches.

## Test a page by using it

`crates/stage` opens a page without a browser. A test presses buttons, types, chooses and reads what is there afterwards. Put these tests in `tests/` of the feature, with a name that says what the person experiences.

```rust
let shelf = Shelf::default().with(playlist("Night Drive"), &[song("Neon", &["The Comets"])]);
let mut page = Stage::new(screen, &shelf).open();
shelf.fails(SourceError::Offline);
page.press("Refresh");
assert!(page.message().contains("connection"));
```

- The page can do no more than a person can. Pressing a button that is missing or disabled fails the test.
- `Shelf` is a source with invented music. `with` adds a playlist, `with_songs`, `with_artists` and `with_plays` add rankings and history. `fails` makes it refuse, `is_slow` lets it answer later, and `keeps_closed` hides one playlist.
- `browser_back` and `browser_forward` press the buttons of the browser, which the page only hears of afterwards. `can_go_back` shows whether a page was left on the way back.
- Some things happen without a press. `press_key` and `tab_to` use the keyboard, `press_with_control` opens a link in a new tab, and `comes_into_view`, `animation_ends` and `picture_breaks` say what a browser would report. `placed` gives every element a place in the window.
- Give every feature tests in which something goes wrong: wrong or empty input, no permission, no connection, a song that is gone, a choice that is not allowed. Check that the page says so and that nothing was changed.
- `open_app` opens the whole app instead of one screen. Use it for everything that depends on who is signed in. `analytify_platform::pretend` then says what the internet and the device answer: `answer_with` for every address, `hold` and `let_go` for a slow answer, `refuse_saving` for a full device, `lose_connection` for a device without internet, `sharing_ends_with` for the share menu, `a_minute_passes` and `come_back`. Without it there is no connection. The tests in `apps/client/src/tests/session` have an invented Spotify and an invented server that you can use again.
- Give invented music a name that the sample data does not have. Otherwise a test cannot tell whether someone sees their own music or the sample.
- Real layout, focus and animation still need the Chrome tests in `apps/client/tests`.

Then break the code on purpose, see the right test fail, and undo it. `cargo mutants --package <name>` does this for the rules. It does not look inside `rsx!`, so change buttons there by hand, for example by removing what a click does.

### Why whole pages had no tests

On 27 December 2026 the tests ran 82% of all lines, but only 17% of the sign-in pages and less than half of the Song League, Compare and friends. The reasons:

1. Tests could draw a page but not use it, so nothing that happens after a click ever ran.
2. The check that breaks code on purpose left pages out, because they were "checked in the browser". For these pages nobody had written the browser tests.
3. Nobody measured which lines run, so the gap was not visible.
4. These pages arrived together with invented data, before every change needed a test first.

The first tests that used these pages found two faults that people would have met. Two checks on GitHub keep it from happening again:

- **No new line without a test.** `tools/coverage/gaps.txt` lists how many lines of each file no test runs. A pull request that adds one fails, and the message names the file and the lines. A new file starts with none.
- **Every rule tested, Changed rules tested.** They now break pages too, not only rules.

Run the first one yourself. It takes a few minutes and also prints the share for each area:

```sh
rustup component add llvm-tools
cargo run -p analytify-coverage
```

When you have closed a gap, add `-- --renew` and commit the shorter list. Never raise a number to get a green result. A line that a test runs is not yet a line that a test checks, so still break it on purpose.

## Replay every workflow

The complete combinations below apply from 0.1.0. Earlier patches need the smaller set in the [release stages](build.md#required-results-by-release-stage). Write scenario IDs from the first feature so the full set can grow from them.

Maintain a scenario list per feature from [the feature requirements](../reference/features.md). Every flow needs a start state, goal, reproducible sample data, steps, expected result, side effects, way back and reset. Give each case a stable ID for the [GitHub test form](github-actions.md). Include deep links and handoffs between features.

1. Enumerate the relevant states for each flow. Include platform and input method, session and role, connectivity, data availability, permissions, sync, collection and notification choices. Document why a dimension is irrelevant or a state is impossible. Test attempts to enter forbidden states as rejection cases.
2. Generate every reachable combination of those states. Cover transitions as well as static screens. Exercise forward, Back, cancel, retry, interruption, restart, permission withdrawal and account switch at meaningful steps. For repeated actions check zero, once, twice and the relevant limit.
3. Check what the user sees, focus, preserved choices, data written or sent, and available recovery. Use realistic tasks without button hints. Record independent completion, confusion and assistance separately from automated correctness.
4. Split the full set across isolated workers. A quick subset on a PR cannot stand in for the full release run. Report expected, executed, failed, blocked and missing IDs by platform. Require device or human evidence for cases automation cannot verify.

Example for a signed-in listener with two devices and a permitted source. Exercise all four choices below online and offline, with and without saved data. That gives 16 starting cases per target before transitions. Offline refers to the client. A separately authorised server may still run.

| Sync | Collection | Expected when the client reconnects |
| --- | --- | --- |
| Off | Off | Only local results and explicitly requested refreshes |
| On | Off | Existing selected data reconciles without new unattended collection |
| Off | On | Retrieve authorised background results without uploading unrelated local history |
| On | On | Merge both paths without duplicate plays or rankings |

From each case, toggle one option, close the app and reopen it. Verify the other option stays unchanged. Also test a revoked session during retry and a cancellation before confirming a new permission.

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
| Export local data, clear the app and import the file | The same rankings and plays return once each. A damaged or foreign file changes nothing. |
| Upgrade an earlier patch and rehearse a restore | Compare account ownership, dates, ranks and individual plays using the [recovery plan](backup-and-recovery.md). |

## Navigation and settings walkthroughs

Run these [screen scenarios](../reference/screens.md) as the relevant features become available. Repeat with touch and keyboard. Record any cases that still need a device or screen reader.

| Start and action | Expected result |
| --- | --- |
| Cold start in Spotify and Iris on both screen shapes. | Compare with the [motion studies](../reference/startup.md). Check a single strike, local light, bars after impact, both contours traced once and a steady outline. |
| Try a fast restore, slow restore, failed verification, reduced motion, resume and return from Spotify. | A ready screen opens promptly. Show status and recovery when needed. Respect reduced motion and avoid replaying the strike on return. |
| Once the landing transition exists, resize while restoring an invitation and repeat after sign-out. | The A lands once in the current header or login wordmark. There is one readable name. Opening the invitation still requires a decision. |
| LOGIN-01, try a theme and cancel. Apply another one and sign in. | Cancel restores the original. SET-02 shows the applied theme. There is no required appearance step. |
| LOGIN-02, enter an ID and open Legal & Privacy. Return without signing in. | Public information is readable and the draft ID survives. No optional service starts. |
| SET-02, reset feature overrides and toggle compact mode with a playlist filter active. | Settings keep their groups. Both layouts switch from tiles to rows. The filter and selection survive. Open Stats, Friends and Settings, restart on this device and check the same choice. Switch back to Normal once and verify all three. |
| SET-08, compare an admin account with a regular account in both densities. | The regular account sees a full-width Legal & Privacy entry. The admin sees two entries in the last group. The four data topics align with the three project topics on wide screens. |
| SET-02, compare two tiles beside four, then three beside four. Increase text size and narrow the window. | Groups sharing a row end at the same height. The next heading clears both groups. Labels wrap and stacked groups fit their own content. |
| SET-03, reduce motion and transparency while viewing the glass design. | Decorative dots stop moving. Controls remain legible on opaque surfaces. |
| LEAGUE-01, open a league with more than three members on mobile and desktop. | Show the current choice, recommendations with their author and expiry, then standings and the league selector. Open all standings and find a rank below third place. |
| Receive one friend request and one league invitation with push off. Open both, then accept the invitation on another device. | With default shortcuts Friends and More each show 1 on mobile. Opening keeps both counts. After sync, only Friends shows 1. |
| STATS-01, filter the list and open Settings. Resize from the desktop top bar to the mobile bottom bar. | Keep the current category and selection. Back restores the filtered list with focus. |
| FRIENDS-01, allow requests only. Mute from the bell and enable again. | SET-05 reflects both changes. Only requests resume. Other features and devices are unchanged. |
| SET-05, deny system permission and reopen the feature bell. | Show the blocked status and recovery action without prompting again. Pending counts and requests remain available in the feature. |
| Open ADMIN-01 as a regular user, then revoke access during an admin session. | The server denies access in both cases. No job details remain visible. Personal settings still work. |

## Before each later milestone

Repeat earlier checks affected by the change. Use the [roadmap](../../ROADMAP.md) to select the relevant walkthroughs below. For 0.8.0 record performance on every target, for 0.9.0 rehearse the [release and rollback](release.md), and for 1.0.0 repeat the full matrix with the release artifacts.

## Feature walkthroughs

Include the [interaction checks](interaction-checks.md) for shared controls, dates, themes and recovery.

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

## Mutation testing

After the normal baseline passes, change one rule at a time in a disposable copy. Run the relevant tests and confirm that the intended assertion detects the error. Never commit the faulty copy. Exercise changed rules on PRs and run the wider campaign on a schedule and before promotion. Shard by module with independent fixtures, bounded time and deterministic seeds. Expose the same selection manually.

| Temporary fault | Test that should fail |
| --- | --- |
| Reverse the rank delta | Going from 18 to 6 is an improvement of 12. |
| Advance the sync cursor before saving | Interrupt the write and verify that the next retry still imports every play once. |
| Accept a share at its exact expiry | At the deadline the former recipient cannot read the item. |
| Merge plays by song ID | Two listens survive a replay of the same batch. |

Report caught, survived, invalid build, timeout and untested separately. Review equivalent changes with reasons. Never count a compiler failure as a caught behavioural error. For a meaningful survivor write the missing regression test, reproduce the miss, then rerun the clean baseline and that mutation. Block promotion on unexplained gaps in affected rules. Keep the report with revision, test IDs, locations and exclusions. Tool choice is separate from the testing requirement.
