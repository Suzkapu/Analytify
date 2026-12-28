# Roadmap

The website and previews for Android, Windows and Linux are published. They work with sample data and show current Stats, History and Playlists from Spotify. Since 27 December 2026 people can turn on sync and automatic collection, and a server keeps their rankings and plays. These parts came earlier than planned, so no step below is complete yet. The first public version should answer one question. Who or what have I been listening to lately?

During 0.x, each patch adds a usable part of the current feature or fixes a problem. The next minor release closes that feature. Patch numbers count up with every release and preview, starting from the published 0.0.28. They do not say which step is finished. A minor version such as 0.1.0 appears only when its milestone is complete. Every public patch needs the [checks for its stage](docs/how-to/build.md#required-results-by-release-stage).

Windows, Linux, web and Android come first. iOS and macOS follow later without a fixed milestone. People with an Apple device can use the website until then.

## Before step 1

- [ ] Agree on the [workspace boundaries](docs/explanation/architecture.md) and [platform targets](docs/reference/platform-support.md).
- [ ] Finish the walking skeleton below on Windows, Linux, web and Android.
- [ ] Choose the [source for rankings and history](docs/explanation/decisions/README.md#which-data-can-we-use) and record its terms, available data and gaps.
- [ ] Check which Spotify uses are permitted for the intended login model. Keep the other features on sample data.
- [ ] Establish parallel [build checks](docs/how-to/build.md) and record cold and warm build times.

### Walking skeleton

Build one thin path through every layer before adding features. Use sample data for everything that is saved. It answers whether the chosen stack works on the first platforms. It is not a public release.

So far GitHub builds the Android and Linux packages on every push with code changes. It starts the Linux app and clicks through the sample on Android in an emulator, where a forged sign-in answer is refused. A complete sign-in with a real Spotify account, the long list, installation on real devices and everything on Windows are still open.

| Try this on each of the four platforms | It works when |
| --- | --- |
| Sign in through the system browser with a Spotify development application. Cancel once, then sign in and restart the app. | The app receives the return, cancellation leaves no session behind and a restart restores the account. |
| Save a sample ranking with 100 songs, close the app, go offline and reopen it. | The same songs appear in the same order with their capture date. |
| Scroll a sample list of 5,000 rows with glass on and off. | Record frame times and memory on a modest phone and on the web. Decide from the measurements whether glass needs a lighter default. |
| Build one package per platform in GitHub Actions and install it. | The installed app opens on a clean device. |

If one platform fails, record the reason and decide on the stack or the platform before starting step 1.

## Steps to 0.1.0 · Login, Stats and History

The steps have no fixed version numbers. The release notes of each version name the steps it completes.

| Step | What should I be able to do? |
| --- | --- |
| 1 | Connect a permitted source or open the sample data and see current Top Songs. |
| 2 | Switch to Artists, select a period, search and open details. |
| 3 | See recently played songs and refresh the list. |
| 4 | Reopen permitted rankings and plays from the local database. Export them to a file and import that file again. |
| 5 | Pick saved dates, compare rankings and see a song’s history when enough data exists. |
| 6 | Connect an optional Analytify account and choose which local data to sync. |
| 7 | Continue on another device without duplicating history. |
| 8 | Enable automatic collection while the app is closed and check the last successful update. |
| 9 | Update from an earlier patch, recover from an interruption and verify my data. |
| **0.1.0** | **Use Stats and History locally, with optional sync and automatic collection available.** |

Genres are in Stats since 27 December 2026. Spotify still sends them with top artists, although its [artist reference](https://developer.spotify.com/documentation/web-api/reference/get-an-artist) no longer lists them. If they stop, the page says so and another source is needed.

From step 6 the online features need a server. The plan is to use the maintainer's existing server and to avoid recurring costs. It already runs sync and automatic collection with a checked daily copy. An encrypted backup in a second location is still missing.

The database, device sync and automatic collection must pass the [0.1.0 checks](docs/how-to/test.md#before-010) before starting Playlists. Users can leave both services off. A missing permission or data source for a required feature keeps the milestone open.

## After 0.1.0

| Milestone | What needs to work by then? |
| --- | --- |
| **0.2.0** | Playlists and favourite tracks. Browse songs, artists and albums, filter the analysis and reopen a large list. |
| **0.3.0** | Friends. Send and handle requests, remove or block someone and manage notifications. |
| **0.4.0** | Private sharing. Share playlists or stats and revoke access without deleting a recipient’s Spotify copy. |
| **0.5.0** | Compare playlists alone or with friends, confirm the selection and save the result. |
| **0.6.0** | Song League. Recommend a discovery and trace the points back to other members’ rankings. |
| **0.7.0** | Complete administration, moderation, scheduling controls and service monitoring. |
| **0.8.0** | Tune performance and verify packages on every supported architecture, including ARM64 on Windows and Linux. |
| **0.9.0** | Release candidate. Rehearse installation, upgrades, recovery and rollback. |
| **1.0.0** | Stable public release. Pass the accessibility, privacy and recovery checks on every supported platform. |

Include settings, permissions, storage, sync and operational controls with each feature that needs them. For example, support stopping automatic updates in 0.1.0 and handling reports when Friends opens.
