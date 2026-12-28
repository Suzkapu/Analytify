# Why these flows?

These are planning notes for the new app. The linked issues explain where a requirement came from. Closing an issue in the previous project says nothing about availability in this one.

## What should I see on the first visit?

Connect Spotify and open Stats. The first useful result is a ranking. A separate welcome page, theme picker and registration screen would all stand between the user and that list. Keep the preview available from the start and let people change their mind in settings.

If someone opened a league invitation, return to that invitation instead. Remember the task across login and check which account actually signed in before showing personal data. See [restoring a session](https://github.com/Suzkapu/Analytify/issues/13) and [separate online features](https://github.com/Suzkapu/Analytify/issues/58).

## What am I comparing?

A four-week ranking saved today and a four-week ranking saved last week overlap. Label both dates and keep the period fixed so the user knows what changed. A date range alone could suggest we calculated a new ranking from all plays between two dates. Use History for individual plays.

For playlists, start the comparison from the first playlist. Comparing two of your own lists needs no invitation. If other people join, agree on the result type first. Switching to All songs could reveal most of a private library.

## Who can see my music afterwards?

A comparison is temporary. A playlist share stays visible until either person ends it. The owner can set an end date if they want one. The owner picks the playlist. Stats can also be requested because the other person gets to choose what to share. Keep these actions separate from accepting a friend request. See [private sharing](https://github.com/Suzkapu/Analytify/issues/149).

A Spotify copy can outlive a share. Explain this before sharing and again when revoking access. Make automatic updates a separate choice so the user knows which copy can change.

## Why does the league reset on Friday?

A shared reset keeps everyone in the same round. Allowing a pick any day avoids missing a whole week because Friday was busy. The trade-off is less scoring time for a late pick. Show the remaining days before confirming. See [weekly picks](https://github.com/Suzkapu/Analytify/issues/181) and the [scoring example](../../reference/song-league.md).

## Why separate sync from automatic collection?

If I open Stats on a second device, I want the ranking I saved on the first one. Sync handles that. If I leave both devices closed for a week, an authorised background service needs to collect new results. Turning on one service should never silently enable the other. Both belong in 0.1.0.

## Why share the UI?

A ranking row should work the same way in Stats and in a comparison. Keep the row, the chart and the themes in Dioxus. Let the operating system handle browser login, credentials and notifications. The [platform plan](../../reference/platform-support.md) lists the device checks.

## Which data can we use?

- The proposed first visit uses a personal Spotify client ID and [PKCE](https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow). The ID identifies the application. The user still signs in with Spotify.
- Confirm that the public distribution model is permitted before releasing it. Section VI of the [Spotify Developer Terms](https://developer.spotify.com/terms) limits credentials per application. Section VII.2 of the [Developer Policy](https://developer.spotify.com/policy) allows one client ID per application. Asking each user for an ID appears to conflict with that and does not establish permission for public access. The login model stays open until this is resolved.
- Check permitted storage duration, unattended access and cross-device transfers for each category before saving or syncing real data. Record the allowed use, expiry and deletion behaviour.
- Review historical comparisons, derived statistics and Song League separately. The [Spotify Developer Policy](https://developer.spotify.com/policy) dated 7 January 2027 restricts analysis and games. Use synthetic examples for unresolved features.
- Build with sample data and use Spotify only where its rules allow it. Two sources for rankings and history are under review. People can request their own listening history from Spotify as a file and import it on the device. [ListenBrainz](https://listenbrainz.readthedocs.io/en/latest/users/api/statistics.html) offers continuous updates, but plays there are public. Check the terms and the origin of the data before choosing.

Decisions from 25 to 27 December 2026, replacing the open points above where they differ:

| Decision | What follows |
| --- | --- |
| The maintainer does not ask Spotify in its developer forum. | Nothing waits for an answer. Own statistics and Song League stay off for all Spotify data. |
| Sync and automatic collection may save rankings and plays from Spotify (27 December). | Everyone can turn them on in the settings, both are off at the start. This replaces the earlier decision to save no history. How it fits Spotify's rules for a public version is still open. |
| Lists from Spotify stay on the device as last seen, until the person signs out. | The app shows them at once and loads only what is new. This is a cache and no history. |
| Points in Song League come from plays outside Spotify. | The league is [an app of its own](../../how-to/song-league-server.md) without the Spotify API and receives plays from a scrobbler. |

Rankings and plays are kept in the project's own format, without a database library. See [how data is kept](../architecture.md#how-data-is-kept). Server job storage, notification providers and further distribution channels still need decisions. Changes to the [tech stack](../../reference/tech-stack.md) require explicit developer approval.

## Who is the first release for?

Decisions from 22 December 2026.

| Decision | What follows |
| --- | --- |
| Windows, Linux, web and Android first. Apple platforms later. | Follow the [platform stages](../../reference/platform-support.md). |
| Offer it in the whole EU to people aged 16 and over. | Check consumer and privacy rules per country before publication. |
| One maintainer runs releases, support and incidents. | Follow the [merge policy](../../../CONTRIBUTING.md#merge-and-push-policy). Work that needs the maintainer's decision waits when they are away. |
| Avoid recurring costs. | Start with the web, GitHub downloads and local use. Run sync and collection on the maintainer's existing server from [roadmap step 6](../../../ROADMAP.md#steps-to-010--login-stats-and-history). |
| Friends find each other through a QR code or link only. | There is no public search for people. |

## Which decisions guide the new design?

The previous app and early sketches explain the tasks people need to complete. The [screen map](../../reference/screens.md) records the current choices. The examples below explain why they fit together.

| Decision | Reason |
| --- | --- |
| Use the segmented A alone as the icon and as the first letter of Analytify. | Its open line suggests a changing rank. The [startup sequence](../../reference/startup.md) follows that same line, then leaves the mark charged. The planned landing reuses the A in the destination wordmark. |
| Keep the background neutral, with small dots that rush along when the page changes and accent-tinted glass on navigation and controls. | A stable surface keeps titles, covers and charts readable. Follow [Apple and Nielsen Norman Group guidance](../design.md#glass-and-motion) and test the actual colour combinations. |
| Use a floating mobile bar and a centred desktop top bar. | Frequent destinations stay visible. A number on each feature shows what needs an answer. More includes only hidden destinations. Notification preferences stay with the bell and Settings. |
| Keep first place in the ranking and give it a larger cover. | Search stays above the list. The ranking keeps its width until selection. History moves the small date picker above the plays. |
| Put cover and title in one card. Keep compact mode available across grouped views. | The whole item is easy to identify. Image and title have separate actions. Feature overrides take precedence over the shared device default. Filters, order and selection survive the switch. |
| Keep Add friend with contacts and replies with requests. | Pending shares and invitations need a decision. People can see who gets access before acting. Show both sources together when comparing playlists. |
| Start Song League with the current week, recommendations and podium. | Recommendations come first because they invite listening. The star chooses the default league. Points come from actual rankings. A full table remains available beyond the top three. |
| Group settings by task and keep administration inside Settings. | Permission changes can alter the tile count. Align neighbouring groups and let the first of three tiles span both rows. Keep public legal information available from Login. |

## How do we deliver these features?

- Follow the [roadmap](../../../ROADMAP.md). Start with Spotify login and rankings. Finish local storage, history, optional sync and automatic collection before playlists. Then add friends and the features that need them. Each patch delivers a usable step toward the next minor release.
- Keep the [shared Rust client and platform adapters](../architecture.md) together. Use local features independently of optional online services. Review [privacy](../../reference/privacy.md), provider permissions, licences and the independent source decision before public distribution.
- Use UTF-8 throughout. Follow the [test-first cycle and workflow combinations](../../how-to/test.md). Run unit tests in parallel on each push and the [results required for each release stage](../../how-to/build.md#required-results-by-release-stage). Keep automated operations, including backups, tests and deployment, [manually accessible in GitHub Actions](../../how-to/github-actions.md).
