# Roadmap

Analytify is in planning. The first public version should answer one question. Who or what have I been listening to lately?

During 0.x, each patch adds a usable part of the current feature or fixes a problem. The next minor release closes that feature. Patch numbers are examples and can move when we need another fix. Keep the [public release checks](docs/how-to/release.md) for patches too.

## Before the first patch

- [ ] Agree on the [workspace boundaries](docs/explanation/architecture.md) and [platform targets](docs/reference/platform-support.md).
- [ ] Test the Spotify sign-in round trip on the priority devices and check public access for the intended login model.
- [ ] Establish parallel [build checks](docs/how-to/build.md) and record cold and warm build times.

## 0.0.1 to 0.1.0 · Login, Stats and History

| Target | What should I be able to do? |
| --- | --- |
| 0.0.1 | Set up my Spotify connection once, sign in and see my current Top Songs. |
| 0.0.2 | Switch to Artists, select a period, search and open details. |
| 0.0.3 | See recently played songs and refresh the list. |
| 0.0.4 | Reopen permitted rankings and plays from the local database. |
| 0.0.5 | Pick saved dates, compare rankings and see a song’s history when enough data exists. |
| 0.0.6 | Connect an optional Analytify account and choose which local data to sync. |
| 0.0.7 | Continue on another device without duplicating history. |
| 0.0.8 | Enable automatic collection while the app is closed and check the last successful update. |
| 0.0.9 | Update from an earlier patch, recover from an interruption and verify my data. |
| **0.1.0** | **Use Stats and History locally, with optional sync and automatic collection available.** |

The database, device sync and automatic collection must pass the [0.1.0 checks](docs/how-to/test.md#before-010) before starting Playlists. Users can leave both services off. A missing permission or data source for a required feature keeps the milestone open.

## After 0.1.0

| First patch | Milestone | What needs to work by then? |
| --- | --- | --- |
| 0.1.1 | **0.2.0** | Playlists and favourite tracks. Browse songs, artists and albums, filter the analysis and reopen a large list. |
| 0.2.1 | **0.3.0** | Friends. Send and handle requests, remove or block someone and manage notifications. |
| 0.3.1 | **0.4.0** | Private sharing. Share playlists or stats and revoke access without deleting a recipient’s Spotify copy. |
| 0.4.1 | **0.5.0** | Compare playlists alone or with friends, confirm the selection and save the result. |
| 0.5.1 | **0.6.0** | Song League. Recommend a discovery and trace the points back to other members’ rankings. |
| 0.6.1 | **0.7.0** | Complete administration, moderation, scheduling controls and service monitoring. |
| 0.7.1 | **0.8.0** | Tune performance and verify packages on every target architecture. |
| 0.8.1 | **0.9.0** | Release candidate. Rehearse installation, upgrades, recovery and rollback. |
| 0.9.1 | **1.0.0** | Stable public release. Pass the full platform, accessibility, privacy and recovery checks. |

Include settings, permissions, storage, sync and operational controls with each feature that needs them. For example, support stopping automatic updates in 0.1.0 and handling reports when Friends opens.
