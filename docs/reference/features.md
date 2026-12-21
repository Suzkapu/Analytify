# Feature requirements

These are the plans for Analytify. Start with the [first visit](../tutorials/getting-started.md) for an example.

## Landing and login

- show what you can do with your Spotify data and a small example of a ranking changing over time
- make **Connect Spotify** the main action. Keep **Preview appearance** optional and available later in settings
- preview a [palette and background](../explanation/design.md) on sample playlists and genre stats. Start with Spotify + Dark
- show the terms, privacy information and permissions before connecting Spotify
- ask for playlist write access when someone chooses to save a playlist
- on the first connection, explain how to register a Spotify application, show the callback address for this platform and ask for the client ID once. Never ask for a client secret
- use Spotify login with PKCE. After a successful return, save the client ID locally and keep the session credentials separate
- on later visits, restore the session or offer **Connect Spotify** with the saved ID. Signing out keeps the ID. **Remove connection settings** clears it on this device
- check [public access and storage permissions](../explanation/decisions/README.md#which-data-can-we-use) before offering this setup publicly
- allow finishing login on another device. Verify the same Spotify account before replacing the client ID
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

### Compare rankings

- show the earlier rank, current rank and difference. Going from #18 to #6 means ↑ 12. Show ↓ for a drop and a dash for an unchanged rank
- use a dot and “New” if the entry was missing from the earlier list. If the earlier list itself is missing, show “No comparison”
- reserve flames for the biggest measurable climbs. New entries have no previous rank to measure a climb from
- use theme roles for movement and respect reduced motion for the flame animation
- expand a row to see the rank over time with #1 at the top. Show the dates and values as text as well. Leave gaps where data is missing

### Songs and artists

- show up to 100 top songs with cover, song name, artist and rank. Show all available top artists with picture, name and rank
- search by song or artist name. Open the picture in Spotify or expand the row for the graph

### Genres

- use the genres of the top artists for the selected ranking
- show genre, rank and actual percentage. Scale the bars to the largest genre. If the first has 28% and the second 14%, the second bar is half as long
- expand a genre to see its rank and percentage over time and the artists that contributed to it

## History

- show the most recent plays first, grouped by day. Show local time, cover, title and artist
- go to a date or search by song or artist. Load older plays as you scroll
- keep repeated plays. Playing the same song twice should show two entries even if you refresh the page afterwards
- open a song to see when else you listened to it and jump to its saved rankings if available
- show the last update and known gaps. Explain the difference between no matches and a day without recorded history

## Playlists

- pin Favourite tracks above the list. Filter by Mine, Saved from others or Shared with me
- search by playlist name and show the filtered count out of the total
- open the playlist on Songs. Switch to Artists, Albums or Analysis without loading it all over again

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
- every picture should link to the matching Spotify page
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
2. Start with **In both**. Switch to **Only in A**, **Only in B** or **All songs**. Count the same Spotify track once and list unavailable songs separately.
3. Preview the songs and the count. If there are no matches, offer **All songs** or change a playlist.
4. Optionally name and save the result as a new private Spotify playlist. Leave the originals alone.

For example, comparing A, B, B, C with B, C, D gives two songs in common, one unique to each side and four in total.

### With other people

- invite someone to a comparison. Show who joined, who disconnected and who left
- choose **In common** or **All songs** first. Explain that All songs reveals even songs only one person selected
- each person privately chooses playlists and confirms what the group may see. Wait for everyone before revealing any songs. Combine each person’s selection first, then apply the chosen mode
- show the result and how much of your own selection made it in. Keep excluded songs private
- if the selection, mode or participants change, hide the previous result and ask everyone again. A disconnect pauses a pending comparison
- let each person opt into their own private copy. If only one copy failed, retry just that copy
- ending the comparison ends access through the room. Keep saved copies

## Friends

- open **Friends → Add friend** and send a single-use link or show the QR code. Allow cancelling a pending invite
- show who sent the request before accepting or declining. Keep incoming and sent requests separate from friends
- open a friend to compare playlists, share something or invite them to a league
- becoming friends shares nothing automatically. When removing a friend, show any separate shares and let the user revoke them
- allow reporting and blocking. Blocking stops contact and private access between the two accounts. Confirm before unblocking and leave old access revoked

## Private sharing

- start from the item or **Private sharing**. Keep **Shared by me**, **Shared with me** and **Pending** together
- show who gets access, what they can see, whether it updates and how to stop sharing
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

## Legal & Privacy

- keep terms and privacy accessible before login and from settings
- explain [what stays on this device](privacy.md) and what enabling each service sends online
- show reports, decisions and reasons privately. Allow the affected user to appeal

## Administration

- show service health, last successful updates and failed jobs. Allow retrying a failed update and reviewing its result
- manage announcements, schedule limits and whether new leagues can be created. Keep existing leagues running when creation is paused
- review reports and appeals, record a reason and notify each person separately. Keep a history of administrative actions
- check permissions on the server for every action. Keep credentials and unrelated private data out of these views

## Navigation

### Menu

- the menu should be available on every page after login and show where you are currently
- group the pages in the menu:
  - Library
    - Playlists
  - Listening
    - Stats
    - History
  - Social
    - Friends
    - Song Leagues
    - Private Sharing
  - Tools
    - Compare playlists
  - Administration
    - only shown to administrators (check needs to be server-side)
- each page should have an icon and a name
- highlight the page that is currently selected
- show the Analytify logo and name in the menu
- show the user picture and name at the bottom of the menu
  - clicking the user opens the settings

#### Desktop

- show the menu as a sidebar on the left side
- the sidebar should stay usable when the screen is smaller or the menu has more entries

#### Mobile

- show the logo and a button to open the menu at the top
- open the menu as a sidebar with the same grouped pages as desktop
- allow closing the menu without selecting a page
- keep Stats, History and Playlists at the bottom without covering the last row
- the bottom navigation should highlight the selected page
- menu buttons need to be usable with touch and keyboard

### Back

- close the open details or dialog first, then go back to the previous page
- keep search, filters, scroll position and keyboard focus when coming back
- use the same order for the back button, browser back and the platform back gesture

### Footer

- show “Powered by Spotify” and link to Legal & Privacy
