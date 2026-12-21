# Why these flows?

These are planning notes for the new app. The linked issues explain where a requirement came from. Closing an issue in the previous project says nothing about availability in this one.

## What should I see on the first visit?

Connect Spotify and open Stats. The first useful result is a ranking. A separate welcome page, theme picker and registration screen would all stand between the user and that list. Keep the preview available from the start and let people change their mind in settings.

If someone opened a league invitation, return to that invitation instead. Remember the task across login and check which account actually signed in before showing personal data. See [restoring a session](https://github.com/Suzkapu/Analytify/issues/13) and [separate online features](https://github.com/Suzkapu/Analytify/issues/58).

## What am I comparing?

A four-week ranking saved today and a four-week ranking saved last week overlap. Label both dates and keep the period fixed so the user knows what changed. A date range alone could suggest we calculated a new ranking from all plays between two dates. Use History for individual plays.

For playlists, start the comparison from the first playlist. Comparing two of your own lists needs no invitation. If other people join, agree on the result type first. Switching to All songs could reveal most of a private library.

## Who can see my music afterwards?

A comparison is temporary. A playlist share stays visible until either person ends it. The owner picks the playlist. Stats can also be requested because the other person gets to choose what to share. Keep these actions separate from accepting a friend request. See [private sharing](https://github.com/Suzkapu/Analytify/issues/149).

A Spotify copy can outlive a share. Explain this before sharing and again when revoking access. Make automatic updates a separate choice so the user knows which copy can change.

## Why does the league reset on Friday?

A shared reset keeps everyone in the same round. Allowing a pick any day avoids missing a whole week because Friday was busy. The trade-off is less scoring time for a late pick. Show the remaining days before confirming. See [weekly picks](https://github.com/Suzkapu/Analytify/issues/181) and the [scoring example](../../reference/song-league.md).

## Why separate sync from automatic collection?

If I open Stats on a second device, I want the ranking I saved on the first one. Sync handles that. If I leave both devices closed for a week, an authorised background service needs to collect new results. Turning on one service should never silently enable the other. Both belong in 0.1.0.

## Why share the UI?

A ranking row should work the same way in Stats and in a comparison. Keep the row, the chart and the themes in Dioxus. Let the operating system handle browser login, credentials and notifications. The [platform plan](../../reference/platform-support.md) lists the device checks.

## Which data can we use?

- The proposed first visit uses a personal Spotify client ID and [PKCE](https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow). The ID identifies the application. The user still signs in with Spotify.
- Confirm that the public distribution model is permitted before releasing it. Section VI of the [Spotify Developer Terms](https://developer.spotify.com/terms) limits credentials per application. Asking each user for an ID does not establish permission for public access.
- Check permitted storage duration, unattended access and cross-device transfers for each category before saving or syncing real data. Record the allowed use, expiry and deletion behaviour.
- Review historical comparisons, derived statistics and Song League separately. The [Spotify Developer Policy](https://developer.spotify.com/policy) dated 7 January 2027 restricts analysis and games. Use synthetic examples for unresolved features.
- Keep an independent source for rankings and league scoring as an open decision. No provider has been selected. Check its permissions and data boundaries before connecting it.

The local database, server job storage, browser session storage, notification providers and distribution details still need decisions. Changes to the [tech stack](../../reference/tech-stack.md) require explicit developer approval.
