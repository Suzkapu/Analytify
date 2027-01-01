# Architecture

Plan for one Cargo workspace with two entry points. The client should work on its own. Run the server for work that needs to continue after the client closes or requires a trusted online service.

## Where does the code go?

The website and all apps are one project. They share everything except the small files in `crates/platform` that talk to one system.

| Layer | Folder | Responsibility | May use |
| --- | --- | --- | --- |
| Core | `crates/core` | Types and rules, such as rankings, plays and what a source allows. Uses no library. | nothing |
| Core | `crates/rounds` | The rules of the Song League: picks, points and standings. The app and the server share them. | Core |
| Data | `crates/storage` | Keeps rankings and plays, exports and imports them, separates accounts and sources. | Core, Data |
| Data | `crates/sync` | Brings the music of one account to the same state on several devices. | Core, Data |
| Data | `crates/collect` | Remembers what a source forgets and notes the gaps. | Core, Data |
| Data | `crates/legacy` | Converts the tables of the previous Analytify. Can be deleted when nobody needs it. | Core, Data |
| Data | `crates/members` | Who belongs to the Song League: invitation links, sessions and keys for scrobblers. Also the rules for friends between accounts, which `apps/server` keeps switched off for now. | Core, Data |
| Device | `crates/platform` | Browser and operating system: login callback, credentials, sharing, clipboard. | Core |
| Source | `crates/spotify`, `crates/sample` | Talk to one provider and convert its answers. | Core, Device |
| Source | `crates/scrobbler` | Reads plays that a scrobbler sends. | Core, Device |
| Interface | `crates/ui` | Shared components, themes, accessibility, loading and error states. | Core, Device |
| Stage | `crates/stage` | Opens pages in tests and uses them like a person. Never ships. | Core, Device, Interface, only for tests |
| Feature | `crates/features/*` | One page or a few that belong together. Features don't know each other. | Core, Device, Interface |
| Feature | `crates/widget` | The widget for the home screen, see [below](#how-the-home-screen-widget-is-drawn). It is no page of the app. | Core, Device, Interface |
| App | `apps/client` | Puts everything together and switches between pages and sources. | everything except the server |
| App | `apps/song-league` | The Song League without Spotify, see [below](#the-song-league-is-an-app-of-its-own). | everything except the server and Spotify |
| Server | `apps/server` | Keeps music for sync and collects while the app is closed, see [how to run it](../how-to/sync-server.md). | Core, Data, Source |
| Server | `apps/song-league-server` | Lets friends into the Song League, receives their plays and counts the points. | Core, Data, Source |
| Tool | `tools/*` | Checks the repository and never ships. | nothing |

`cargo test` checks these rules in `tools/structure`, together with the approved libraries and a limit of 800 lines per file. A pull request that breaks one fails. The few exceptions and their reasons are listed there.

The previous app broke because the same rule lived in several places: in Angular services, a worker, database functions and edge functions. Screens talked to the database directly, so every change to a table could break any of them. Now a rule exists once, in the lowest layer that needs it, and has a test there.

## How the last answers are kept

`RecentSource` in `crates/core` repeats what the source answered last. A screen shows that at once, while the source is asked only for what is new. Liked songs are read up to the first known one. A playlist is read again only if its `snapshot_id` changed, and only from its end if songs were added there. After a week a list is read as a whole again. `apps/client/src/cache.rs` keeps these answers on the device under `analytify-answers` or in `answers.log`. A new answer replaces the old one, so no history grows there. Signing out deletes everything.

## How the home screen widget is drawn

A widget lives on the home screen, where no Rust of ours runs. `crates/widget` therefore decides ahead what every size shows, as a tree of parts such as a heading, a row or a cover. `apps/client/src/widget.rs` fills it from the current source, and `crates/platform` writes it with its pictures to the app's private folder. The file holds one view for each list and period. A touch on a heading switches between them without the app. `Widget.kt` draws each part with the layout of the same name. From Android 12 on it sends every size of a view, and the home screen picks one. The size that a home screen reports can be far from the real one, so nothing is left out by it. Lists stand directly in the layout of the frame, because a list inside an added part stays empty when a home screen draws in the background. Older systems get the closest design. A test compares both sides, so a part without a layout fails. A widget for another system would read the same file.

## How data is kept

A source such as Spotify only knows the current rankings and the last 50 plays. `KeptSource` in `crates/collect` wraps a source, saves what its rules allow and answers for earlier days. `KeptSource::start` asks the source whose data it is. Without a permanent ID nothing is saved. Screens use it like any other source. The app starts it in `apps/client/src/saving.rs`. Without permission to save, no file or database is created there. Settings gets export, import and deletion as functions and does not know how records are kept.

- **`Library`** holds the rules of one account at one source. It has no function that takes another account, so mixing two is not possible by mistake. `clear` removes everything of one origin.
- **`Engine`** only keeps text under a key and saves several changes together or not at all. There is one for memory, one for a file and one for IndexedDB in the browser. Every engine has to pass the same tests in `contract.rs`. For IndexedDB they run in Chrome.
- **Keys describe the record.** A ranking is its list, period, time and entries, a play is its song, its time and what that time means. The same record from a second device, an import or the server therefore never counts twice.
- **Records stay as they are.** A play only gains details, such as [a second time](../reference/data-model.md#one-play-with-two-times). Each list that differs is kept. The day shows the last one, but an incomplete list never hides a complete one. If a list stays the same all day, only its first and last time are kept. Removed records leave a note, so an old export does not bring them back. Their earlier lines are erased from the file as well. Only the browser decides itself when it frees its space.
- **Gaps are honest.** A time is recorded, a gap or unknown. A song is only called new if the earlier list was complete.
- **One at a time.** Whoever saves takes a turn before reading, so two open tabs never decide on something that the other one is just changing.
- **Storage rules come from the source.** Without permission nothing is written. With a limit, `forget_expired` removes what is too old.

An `Archive` is one account in one JSON file. It is the export, the way to another device and the only door for data from outside. It is checked completely before anything is written. `tests/fixtures/archive-1.json` was written by the first version and must stay readable. `Archive::table` also writes plays or rankings as CSV for a spreadsheet. That is only for reading and can't be imported.

The [data model](../reference/data-model.md) lists the fields and the rules for data from the previous app.

With Spotify, saving starts when someone turns on sync or automatic collection in the settings. Both are off at the start.

## How devices get the same music

Devices never talk to each other, they all meet at `apps/server`. `crates/sync` contains both sides:

- **Marks instead of a list of changes.** The library gives each month of its records a mark. A device compares its marks with those of the server and exchanges only the months that differ. There is no position in a list that could be wrong, so an interruption costs nothing but the rest of that round.
- **Both sides merge.** A month is an archive, and importing it only adds what is missing. The order in which devices come does not matter, and doing it twice changes nothing. Removed records leave a note that travels along.
- **Deleting online starts over.** The account then gets a new generation. A device that still knows the old one stops instead of bringing everything back.
- **A device has a key of its own.** It gets it by showing a Spotify access token once, and only the SHA-256 of the key is saved. Accounts are recognised by their permanent Spotify ID.
- **Collecting has a permission of its own.** Spotify replaces the key for renewing a permission each time it is used, so the server never shares one with a device. A new one is saved before it is used. `KeptSource` asks for plays every hour and for lists once a day, the same way as in the app.
- **Nothing is saved after a no.** Whoever stops collecting or deletes the data while an answer is on its way closes the gate for that round.
- **Old data waits.** The import of the previous Analytify only knows an older ID. Its records stay apart until someone signs in whose account has that ID.

## Work without Spotify

The app must be complete without Spotify. Only `apps/client/src/provider/spotify.rs` knows `crates/spotify`. Built with `--no-default-features`, the app does not contain the crate at all, and a check builds it that way. To remove Spotify for good, delete that file, the `spotify` feature and the crate.

Each source has its own area in the library and its own `Capabilities`. Analysis, friends and games are separate switches, because providers allow different things. Data of one source never fills a page of another.

## The Song League is an app of its own

As we read Spotify's rules, an app that uses its connection may contain no game, not even with data from elsewhere. `apps/song-league` is therefore built without `crates/spotify`, and `tools/structure` fails if a crate contains both Spotify and the league or its rules. The one exception is `apps/client`, which still shows the league with invented data.

Points come from daily lists that `Listening` in `crates/rounds` counts from plays. A play only counts if it names a known service other than Spotify. A member without such plays in the last four weeks has no list and does not count on that day. The same applies to a day without a recording. The most points a member can give are the number of songs in that list, at most 100.

`crates/scrobbler` reads what scrobblers send in the format of [ListenBrainz](https://listenbrainz.readthedocs.io/en/latest/users/json.html):

- Any trace of Spotify in a play makes it a Spotify play. Another service only counts if its exact name is known. Plain YouTube, a browser or two answers that contradict each other stay unknown. If a play arrives twice and one of the two says Spotify, it is a Spotify play.
- Scrobblers rarely send an ID for a song. Its first artist and its title take that place, without guests and differences in capital letters. Two spellings that differ more than that are two songs.
- A repeated delivery counts once, and one bad entry does not cost the others.

According to their source code, Web Scrobbler names the service, while Pano Scrobbler for Android only names the player in the version from GitHub and not in the one from Google Play. Neither has been tried on a real device.

Friends join `apps/song-league-server` with an invitation link, without a password or an email address:

- The owner makes the first link on the server itself. Only the owner invites others. A link works once and for a week.
- The device that opened the link gets a session. It ends a year after its last use. After a lost device the owner makes a new link, and using it ends the older sessions of that member and removes the key of their scrobbler.
- A scrobbler has a key of its own, which opens nothing else. Of links, sessions and keys only the SHA-256 is saved.
- Plays from Spotify or of unknown origin are thrown away and never saved. Others are deleted after 100 days, because no round needs them any more. Whoever leaves takes their plays along.
- Everything is in one file, written by one thread, so two requests can't overwrite each other.

There is one league for each server, and everyone who joins is in it:

- Members recommend songs that they heard themselves, because only those have the same ID as in the lists of the others.
- The server works out the lists from the saved plays whenever someone looks. A phone that was offline can still deliver plays for a round until two days after its last day. Then only the points are kept and the pick is deleted.
- Members get the length of each list and the ranks of picked songs, never the other songs on it. For each song they heard themselves they also learn whether it is too well known to be picked, but not by whom or on which rank. The page for joining says so.
- Whoever leaves takes picks and points along. In rounds that still count, the others lose the points that came from that person.

Whoever is not signed in sees an invented league. They only get to a server when someone starts the workflow "Song League". They still need an address, and must never receive data from the first app.

## Replace the old collector

This plan applies as long as Analytify keeps collecting from Spotify. The old service keeps running and keeps writing to the old tables until the new one has proven itself. Nothing in the old database is changed.

1. The workflow [Old data](../how-to/sync-server.md#take-the-data-of-the-previous-analytify) reads the old tables with `crates/legacy/export.sql` and imports them into the new server. It can run as often as needed. Days that can still change wait for the next run.
2. The new collector runs next to the old one. Overlapping plays count once, because their keys are the same.
3. Compare both for at least two weeks. The new one must not miss a play or a day that the old one has.
4. Stop every copy of the old collector: the service `analytify-sync` and the older version that a scheduled job starts. They share one job list, so stopping only one leaves the other collecting. Check that no new rows arrive, import a last time after the end of that day, and only then plan what happens to the old database.

## How a feature works

Keep the feature’s data types in its model, user actions in its service and the current selection and loading state in its screen state. Screens and feature-specific components render that state. Move a component into the shared UI when another feature needs the same behaviour.

For example, when someone switches from four weeks to six months in Stats:

1. The screen asks the Stats service for the selected account, ranking type and period.
2. The service reads any permitted local result and shows its date. The Spotify adapter requests fresh data directly from Spotify.
3. Discard a late response if the account or selection has changed. Only replace a saved ranking after the whole result arrives.
4. If the refresh fails, keep the previous permitted result, show when it was updated and offer retry.
5. If sync is enabled, queue eligible changes for the selected account. A sync failure leaves the local result usable.

Keep the core independent of Dioxus, platform APIs and provider-specific responses. Use the same traits with sample data in tests. A future source must identify which features it supports and keep its records separate from other sources.

## Which services do I need?

| Task | Where it runs |
| --- | --- |
| Connect Spotify, fetch current music data and read permitted local data | Client, without an Analytify account |
| Sync selected data between devices | Optional Analytify account and Supabase |
| Collect data while the app is closed | Optional [Rust backend](backend.md) with separate permission |
| Friends, private access, group comparisons, leagues and administration | Online service with server-side access checks |

Personal sync and background collection are independent choices. A friendship never grants access to personal history. The website and server may share a machine and must be deployable separately. See the [platform boundaries](../reference/platform-support.md) and [technology choices](../reference/tech-stack.md).

## Add a feature without duplicating platforms

1. Start with one observable outcome and a failing Rust test. Define the feature ID, routes, actions, source capabilities, account scope, access checks, offline result and unsupported state. Keep service and UI independent of the platform selection.
2. Create the crate in `crates/features/`, add it to `apps/client/src/features.rs`, give it an address in `pages.rs` and a place in `Feature` in `crates/ui`. A test and the compiler name every step that is missing. Tabs, mobile shortcuts, badges and saved layouts follow from `Feature`. Its names are saved on devices, so never rename one.
3. Reuse shared controls and one state owner. A sheet and a side detail observe the same selection. A resize changes its presentation without restarting the request, resubscribing, writing preferences or resetting progress. Keep lists keyed by stable item or occurrence identity.
4. Put capability detection and native fallbacks behind the platform adapter. For example, Friends supplies the invite action and its lifetime. The adapter opens system sharing or offers clipboard access. Test both outcomes and cancellation with identical domain rules. Keep operating-system checks out of the card itself.
5. Declare migrations, API compatibility, privacy, release notes, [adaptive layout evidence](design.md#layout-at-any-size) and applicable packages in the PR. Exercise the new feature alongside a second consumer of each changed shared control. Keep affected dependants in the build graph. Fix a shared defect at its source.

## Add a source

1. Write a crate that implements `MusicSource` and converts the answers into core types. Test it with invented answers.
2. Add its name to `SourceId` and to the saved names in `crates/storage`. Its records then have their own area.
3. Set its `Capabilities`: which pages it can fill, what may be saved and for how long, and whether analysis, friends and games are allowed. Screens hide the rest.
