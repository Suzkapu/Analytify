# Feature requirements

These are the plans for Analytify. Use the [shared layout and image actions](../explanation/design.md#use-the-same-actions-everywhere) across features. The [source checks](../explanation/decisions/README.md#which-data-can-we-use) apply to all examples. Start with the [first visit](../tutorials/getting-started.md) for an example.

## Login

Follow the [startup and login sequence](startup.md) for the initial destination and recovery paths.

- show [Login](screens.md#first-visit) first on a new device. Include a short explanation of what you can do with your Spotify data
- make **Connect Spotify** the main action. Open the same optional **Appearance** panel here and in Settings
- preview a [palette and background](../explanation/design.md) on a sample ranking. Start with Spotify + Dark
- include the [agreement action](privacy.md#do-we-need-an-agreement-control), privacy link and current permissions directly in setup
- ask for playlist write access when someone chooses to save a playlist
- on the first connection, explain how to register a Spotify application, show the callback address for this platform and ask for the client ID once. Never ask for a client secret
- use Spotify login with PKCE. After a successful return, save the client ID locally and keep the session credentials separate
- on later visits, restore the session or offer **Connect Spotify** with the saved ID. Signing out keeps the ID. **Remove connection settings** clears it on this device
- check [public access and storage permissions](../explanation/decisions/README.md#which-data-can-we-use) before offering this setup publicly
- offer [device linking](startup.md#link-another-device) and adding another account from Login and Account & connections. Verify the account before replacing a connection. Isolate drafts, credentials and saved results per account
- while restoring a session, wait for the account check before showing any personal data
- if login is cancelled, keep the theme and let the user try again. If access expires, show **Reconnect Spotify**
- open Stats by default. Return to a pending invitation or interrupted action when applicable. Always show the choice before accepting anything
- ask the user to sign in or register with Analytify when they choose an online feature that needs it

## Stats

Show the current ranking as soon as Spotify returns it. A saved ranking records where songs or artists placed on a given date. History records individual plays. Having one does not mean the other is available.

- start with **Songs → 4 weeks** and the latest available ranking. Show when it was saved and allow a manual refresh
- switch between Songs, Artists and Genres without losing the date, period or comparison
- the period tells you how far back the ranking looks. Choose 4 weeks, 6 months or 1 year
- the calendar tells you when the ranking was saved. Mark the available dates for the selected period
- select one date to look at an older list. **Compare** suggests the previous saved ranking for the same period. Allow changing either date and label both actual dates
- if there are fewer than two saved dates, show what is available and explain what is missing
- search without matching case. Keep the original ranks when filtering
- turn on **Search past rankings** to also find entries that dropped out. Show the last matching date, period and rank and let the user open that list

### Dates and defaults

Use a short period control that slides open at its trigger. Reuse one calendar wherever history is available. Label the question it answers.

| Context | What a date means |
| --- | --- |
| Stats | One saved snapshot or two endpoints for comparison, both for the same period. Mark available dates for that category. Never infer a ranking between captures. |
| History | A local day or inclusive range of plays. Mark recorded days, partial coverage and gaps. Compare two labelled windows with their own coverage. |
| Playlist analysis | When a song was added. Keep this range separate from release dates. Compare saved versions only where real versions are available. |

Comparison starts off. **Settings → Appearance → Stats** can open the same view with comparison enabled and suggest the previous capture, one week earlier or one calendar month earlier. Allow changing either endpoint or turning comparison off in place. If the target date is missing, the proposed fallback is to keep the current result, identify the unavailable date and offer the nearest earlier capture for explicit selection. Do not silently move a date. Clamp a month-end target to the last day of the shorter month. Recheck availability after changing the period.

### Compare rankings

- show the earlier rank, current rank and difference. Going from #18 to #6 means ↑ 12. Show ↓ for a drop and a dash for an unchanged rank
- use a dot and “New” if the entry was missing from the earlier list. If the earlier list itself is missing, show “No comparison”
- reserve flames for the biggest measurable climbs. New entries have no previous rank to measure a climb from
- use theme roles for movement and respect reduced motion for the flame animation
- open a row for details in a mobile sheet or desktop side panel to see the rank over time with #1 at the top. Show the dates and values as text as well. Leave gaps where data is missing

### Songs and artists

- show up to 100 top songs with cover, song name, artist and rank. Show all available top artists with picture, name and rank
- search by song or artist name. Open the picture in Spotify or open the row for the graph

Start with the ranking centred or wide. Keep first place prominent in its usual position. Leave the entire width available until someone chooses a title. On desktop try one third for the ranking and two thirds for details, allowing the ranking up to half for longer text. If both would be cramped, use the mobile sheet with a grip and a labelled close action. Show the song, artist, selected dates, movement, chart and a readable list of earlier ranks in this detail view. Open an earlier list from a dated rank and allow returning.

Choose another title to replace the details. Choose the active title again, close, press Escape or go Back to clear selection and restore the old width, scroll position and focus. On phones dismiss the sheet before interacting with the underlying list. Switching category clears unrelated selection. Artists use the same card and compact row patterns.

### Genres

Show the Genres tab for every source that returns genres with its top artists. Spotify does, but no longer documents the field. If it is missing, say that the genres are incomplete. Days saved without genres, such as those from the previous app, can't be compared.

Show each genre's rank, bar and percentage. Expand to see the contributing artists and past values. Use the largest share across both dates as the common bar maximum. Mark the earlier value with a tick and a shaded segment. Show both dated values on hover, keyboard focus or tap and in a text alternative. Distinguish an unavailable snapshot from an absent genre in a complete one.

**Proposed calculation for review.** Count each distinct top artist once. Split one unit equally across their distinct genres. Assign a confirmed empty tag set to Unknown. Missing responses mean incomplete data. Divide each genre's units by the artist count. Label this “Share of top artists”. It describes the distribution of tags across artists.

With one artist tagged Pop and Rock, another tagged Pop and a third without tags, Pop gets 1.5 units, Rock 0.5 and Unknown 1. The displayed shares are 50%, 17% and 33%. Round down first and distribute remaining percentage points by largest fractional remainder, breaking ties by stable genre key. Compute before filtering and group hidden shares under Other. Each complete non-empty date totals 100%. Keep full precision for sorting and comparisons. Show an empty or incomplete state when a total cannot be calculated.

## History

Keep the date controls above the plays. **Refresh** asks the provider for recent plays on this device. **Sync now** exchanges permitted history with the optional service only when History is in the enabled sync scope. Show the last success and any pending transfer. If disabled, offer a link to the scope in Settings. Opening it transfers nothing. Keep refresh usable without sync. Neither action enables scheduled collection. A retry preserves the date, selected song and scroll position.

- show the most recent plays first, grouped by day. Show local time, cover, title and artist
- go to a date or search by song or artist. Load older plays as you scroll
- keep repeated plays. Playing the same song twice should show two entries even if you refresh the page afterwards
- open a song for its recorded play count and timestamps in the selected window. Compare another window and jump to saved rankings when available. Label partial counts as recorded plays and show gaps beside the count
- show the last update and known gaps. Explain the difference between no matches and a day without recorded history

## Playlists

- pin Favourite tracks above the list. Filter by Mine, Saved from others or Shared with me
- search by playlist name and show the filtered count out of the total. Combine multiple filters as removable chips. Match any selected value within one filter and all active filters across categories
- sort by custom order, name or song count in either direction. Keep Favourite tracks pinned. Resolve ties by name and stable ID. Keep unknown counts last. Preserve manual order when switching sorts and offer Undo after reordering
- open the playlist on Songs. Switch to Artists, Albums or Analysis without loading it all over again. Keep the playlist header in view. Expand songs, artists and albums in place with a visible return path to the parent tab

### Songs

- search by song title or artist. Show the cover, title, artist and album
- expand a song to see length, release date, explicit label and date added where available

### Artists

- search by artist name. Show the picture, name and number of songs in this playlist
- include featured artists by default. Turn off **Include features** to see only the main artists
- expand an artist to see exactly the songs counted above. Changing the toggle updates both the count and the list

### Albums

- search by album or artist. Show the cover, album name, album artist and how many songs are in this playlist
- expand an album to see those songs, the release date and an option to view the full album
- keep personal likes separate. For example, 3 songs in this playlist and 7 liked out of 12 on the album


### Analysis

- show an overview of the selected playlist or favourite tracks
- display:
  - total amount of songs
  - amount of artists
  - amount of albums
  - total length of the playlist
  - amount of explicit songs
  - average song length
- show the top artists and top albums that appear most often in the playlist
  - show the amount of songs for each artist or album
- show the oldest and newest released song in the playlist
  - display the song name, picture and release date
- show the shortest and longest song in the playlist
  - display the song name, picture and length
- use the shared [picture action](../explanation/design.md#use-the-same-actions-everywhere) when a matching Spotify page is available
- show a loading state while the playlist data is being analysed
- if there is no data for a statistic show that it is unavailable

### Working with a playlist

- open a playlist once and reuse what has loaded when switching tabs. Show the title and first songs as soon as possible and the count loaded if the total is known
- keep the controls in the same place. Use the search and sort options for the current tab and remember them separately
- start analysis with the whole playlist. Choose how many recently added songs to include or pick a range of dates when songs were added
- show the applied filter and how many songs it includes. Flag missing dates and offer **Reset**. Release dates still refer to the music itself
- choose **Compare** to start with this playlist selected or **Save a copy** for a separate private Spotify playlist. Only offer **Share** to the owner. Never include a received private share in a group comparison

## Compare playlists

### On your own

1. Choose two playlists, favourite tracks or a public Spotify playlist link. Show who owns each list. Explain if a link is invalid, private or unavailable.
2. Place the two covers and names above the songs on both devices. Use a diagram of two overlapping shapes. Start with the intersection selected. Let each outside region isolate songs unique to that named playlist and let the whole outline select the union. Give each region a label and count, such as “Only in Morning · 8”. Keep equivalent keyboard and touch controls.
3. Show results directly underneath. Mark each song with its source name or both names. Use shape and text as well as tint. Count a Spotify track once and list unavailable songs separately.
4. Preview the songs and the count. If there are no matches, offer **All songs** or change a playlist.
5. Open **Build manually** only on request. Start with the visible selection, let people add or remove individual tracks across source filters and keep a running count. Preview and apply the draft or cancel to restore the previous result. Recheck the selection if a source changes.
6. Optionally name and save the result as a new private Spotify playlist. Leave the originals alone.

For example, comparing A, B, B, C with B, C, D gives two songs in common, one unique to each side and four in total.

### With other people

Use a shared waiting room. Each person sees the chosen mode and each member's state (choosing, ready, disconnected or left). Only the person making a selection sees their playlist names, covers, counts and draft. A member can withdraw readiness to edit. Show who still needs to confirm without showing their choices. Bind readiness to the current room revision. Reconnecting restores the current state from the service. Discard old confirmations after a change and reject late results from an earlier revision.

- invite someone to a comparison. Show who joined, who disconnected and who left
- choose **In common** or **All songs** first. Explain that All songs reveals even songs only one person selected
- each person privately chooses playlists and confirms what the group may see. Wait for everyone before revealing any songs. Combine each person’s selection first, then apply the chosen mode
- show the result and how much of your own selection made it in. Keep excluded songs private. Allow **Build manually** for a personal copy using only the confirmed result. Editing this private draft leaves the room unchanged. Invalidate the draft if access to its result ends. Never expose private source membership through the diagram or badges
- if the selection, mode or participants change, hide the previous result and ask everyone again. A disconnect pauses a pending comparison
- let each person opt into their own private copy. If only one copy failed, retry just that copy
- ending the comparison ends access through the room. Keep saved copies

## Friends

- open **Friends → Add friend** in a mobile sheet or a small panel anchored to the desktop action to show a single-use QR code and one **Share link** action. Use system sharing including clipboard where supported. Fall back to Copy link when sharing is unavailable. Allow cancelling a pending invite
- people can only be added through that code or link. There is no search by name
- show who sent the request before accepting or declining. Keep incoming and sent requests separate from friends
- open a friend to compare playlists, share something or invite them to a league
- becoming friends shares nothing automatically. When removing a friend, show any separate shares and let the user revoke them
- allow reporting and blocking. Blocking stops contact and private access between the two accounts. Confirm before unblocking and leave old access revoked

## Private sharing

- start from the item or **Private sharing**. Keep **Shared by me**, **Shared with me** and **Pending** together
- show who gets access, what they can see, whether it updates and how to stop sharing
- keep a share active until either person ends it. Let the owner set an optional end date
- choose a friend or create a revocable invitation for one person. Have the owner confirm who claimed the link before granting access
- show expired, cancelled and already used invitations without revealing private content

### Playlists

- the owner starts the share and chooses the playlist. The recipient can accept or decline
- after accepting, open the playlist under **Shared with me**. Show the last update and allow an optional private Spotify copy
- keep a one-time copy unchanged. Offer **Keep updated** separately and explain that future updates replace the contents of that copy. Retry interrupted updates on the same playlist
- the owner can revoke access and the recipient can remove the share. Stop updates, retire the link and leave the recipient’s Spotify copy untouched

### Stats

- **Share my stats** lets someone view the saved rankings I select
- **Request their stats** asks the other person to choose what I can see. They can decline
- show whose stats are open and keep them read-only. Access is one way and excludes listening history
- let either person end access. A new request needs a new decision

## Song League

Create or join a league, recommend one discovery a week and see how it ranks with the others. See [weekly picks, scoring and membership](song-league.md).

## User settings

Use the [category list](screens.md#settings) for all settings. The [View shortcut](../explanation/design.md#compact-mode) edits the same per-feature choice as Settings. Keep detailed notification choices in Settings and provide a [feature shortcut](notifications.md#notification-controls) in the page header.

### Sync and automatic collection

- leave both off by default. Opening Stats or History can refresh the current device directly
- **Sync** lets you select permitted rankings and plays to keep across devices. Preview the first upload before confirming
- **Automatic collection** lets an authorised service collect new results while the app is closed. Show the data needed for each job and let the user stop it independently
- show pending transfers separately from missed collection windows. Sync can copy an existing ranking but cannot recreate a day that was never collected

### Account and device

- open your profile to change appearance, manage connections, sync, automatic updates, notifications and blocked accounts
- show which settings apply to this device and which apply to the account
- let the user choose what to sync and show progress, last success and retry. Keep personal sync separate from sharing
- for automatic updates show what runs, why, the next update and the last successful one. Allow slower intervals within the service limits
- explain which updates a feature needs and how to stop them. Recheck when leaving a league or ending a share
- keep invitations, requests and decisions available in the app even with push off. Open the related item from a notification and explain if it expired
- show whether notifications on this device are on, off, denied, unsupported or need repair. Link to device settings if permission was denied

## Home screen widget

The Android app has a widget for the home screen. Someone adds it in **Settings → Appearance** or from the list of widgets on the phone.

- it can be as small as one cell and has no upper limit. Each size has a look of its own: one cover, a line with the first song, a cover with its name, a wall of covers, a ranking, two lists beside each other, and at the largest sizes short versions of the other lists
- it shows top songs, top artists, top genres and what was played last. The settings choose which of them, and the period it starts with. One list always stays
- every size says what it shows, at the smallest with the logo and a word
- a list fills the height and scrolls. Below Android 12 it shows as many entries as fit
- arrows say who climbed or fell since the newest saved day that is at least a week old. Genres are rings with their shares. Plays come with a bar for each of the last seven days, with the same numbers as in the history
- a touch on a heading shows the next list, one on the period the next period. Each widget remembers its own choice until the settings change. A song or artist opens in Spotify, everything else in the app
- it uses the colours and the language of the app, and follows a larger font of the phone with fewer entries instead of cut ones
- it changes when the app is open. Without a widget on the home screen nothing is written for it
- signing out empties it, because anyone who sees the home screen sees the songs
- an iPhone widget can only come inside an iPhone app. It can read the same description of sizes and parts

## Legal & Privacy

- keep terms and privacy accessible before login and from settings
- explain [what stays on this device](privacy.md) and what enabling each service sends online
- show reports, decisions and reasons privately. Allow the affected user to appeal

## Administration

Open [Admin settings](screens.md#admin-settings) from Settings and reuse the same layout.

- show service health, last successful updates and failed jobs. Allow retrying a failed update and reviewing its result
- manage announcements, schedule limits and whether new leagues can be created. Keep existing leagues running when creation is paused
- review reports and appeals, record a reason and notify each person separately. Keep a history of administrative actions
- check permissions on the server for every action. Keep credentials and unrelated private data out of these views

## Navigation

Use the [mobile and desktop navigation](screens.md#mobile-and-desktop) after login. Keep the menu order, selected page and Back behaviour consistent. Show the Analytify logo and name, label each destination and keep Settings easy to reach from the profile.

### Footer

- show “Powered by Spotify” and link to Legal & Privacy
