# Screens and navigation

Planned screen map. An ID identifies a destination or a reusable panel. Loading, errors and expanded rows are states of that destination. Use the same ID in a design review and a [workflow test](../how-to/test.md#replay-every-workflow).

## First visit

See [startup and session restoration](startup.md) for the transition into the first screen.

**Login → Connect Spotify → Stats** is the shortest path. Show Login first on a new device or after sign-out. Someone with a valid session can go straight to Stats or back to the invitation they opened.

| ID | What the user sees | What happens next |
| --- | --- | --- |
| LOGIN-01 | Analytify, one sentence about the app, **Connect Spotify**, **Appearance** and **Legal & Privacy** | Connect opens setup if needed. The other actions return to the same login screen. |
| LOGIN-02 | Spotify application setup with callback address, copy action, client ID and help | Explain invalid input beside the field. Keep the entered ID if the user opens help or changes the theme. |
| LOGIN-03 | Permissions, terms and the action to continue to Spotify | Wait for the return. On cancellation offer retry. On success save the configuration and open the intended destination. |
| LOGIN-04 | Restoring the session or **Reconnect Spotify** | Keep personal content hidden until the account is verified. Allow changing the connection. |

Use the same Appearance panel as in Settings. Preview palette and background immediately on a sample ranking. **Apply** keeps both on this device. **Cancel** or Back restores the previous pair. Start with Spotify + Dark. The user can skip this entirely. There is no separate welcome or theme step.

## Mobile and desktop

Apply the [shared tile or list preference](../explanation/design.md#compact-mode) on every screen with repeated items. Use available space to choose the layout. A narrow desktop window can use the mobile navigation. Do not lose the current page, search, selected date or unsaved choices during a resize.

| Area | Mobile and narrow windows | Desktop and wide windows |
| --- | --- | --- |
| Main navigation | Use a floating bottom bar with labelled icons for Stats, History, Playlists, Friends and More. More opens Sharing, Compare and Song League. | Use a fixed top bar with the wordmark on the left, destinations centred and Settings on the right. Show all seven destinations in mobile order when they fit. |
| Header | The menu at the top left opens the shared sidebar with all destinations. Centre the wordmark and keep Settings on the right. | Move trailing destinations into More before the labels collide. Switch to mobile navigation when the bar no longer fits. |
| Settings | Open a category as a page. | Show the category list beside its details when both fit. |
| Feature notifications | Quiet bell at the right of the page title. Open a bottom sheet. | Same bell in the page header. Open a popover anchored to it. |
| Back | Dismiss the active sheet, dialog or menu first. Then return to the previous level. | Escape closes the active overlay. In-app and browser Back follow the same history. |

Highlight the current destination, including More when it contains the open feature. Give icon controls accessible names. Hide unreleased destinations and empty menus. Keep the last row clear of the keyboard, safe areas and bottom bar. Show [pending counts](notifications.md#pending-actions) on the relevant destinations.

## Settings

Group categories under **This device** (Appearance, Accessibility), **Account & services** (Account & connections, Sync & automatic collection, Notifications, Privacy & data) and **Information & administration** (Legal & privacy and, for administrators, Admin settings). Link to the public legal topics from Login as well. Group those topics under Data & rights and About Analytify. Keep source code and licences together under About Analytify. Use the same [adaptive tile layout](../explanation/design.md#compact-mode) for both screens.

Open **Settings** from the labelled gear or profile. Show the category name, a short description and a useful current value. For example, “Appearance · Iris, Dark” and “Notifications · Off on this device”. Keep the same categories and order on both layouts. A direct link opens the requested category. Back returns to the originating screen.

| ID | Category | What belongs here |
| --- | --- | --- |
| SET-01 | Account & connections | Current Spotify account, reconnect, change client ID, optional Analytify account, connected devices and sign-out |
| SET-02 | Appearance | Palette, background, compact mode, preview and restore defaults. Reuse this panel on Login. |
| SET-03 | Accessibility | Text size preview, reduced motion and system preferences. Keep essential keyboard and screen reader support available by default. |
| SET-04 | Sync & automatic collection | Separate switches, scope, first upload preview, intervals, last success, next run and retry |
| SET-05 | Notifications | Delivery on this device, permission status and [events by feature](notifications.md#notification-controls) |
| SET-06 | Privacy & data | Who has access, blocked accounts, export, clear temporary files, delete stored data and account deletion |
| SET-07 | Legal & Privacy | [Plain-language information](privacy.md#legal-and-privacy-screen), contact, terms, licences and source |
| SET-08 | Admin settings | Visible only after checking administrator access. Keep service-wide controls separate from personal preferences. |

Show one decision per row and mark its scope as **This device**, **My account** or **Entire service**. Save simple preferences immediately and show failures beside the control. Restore the last saved value on failure. For uploads, permissions and destructive actions explain the effect before confirmation. Keep deletion separate from sign-out. Hide personal actions before login and keep the public legal pages available.

## Admin settings

Reuse the Settings list, detail panel, switches, status messages and confirmation dialog. Keep **Admin settings · Entire service** visible in the heading. Do not add a separate dashboard or a second main navigation entry.

| ID | Category | What the administrator can do |
| --- | --- | --- |
| ADMIN-01 | Service health | See status, last success and failed jobs. Open one job, check eligibility, retry and inspect the result. |
| ADMIN-02 | Updates & limits | Review schedule limits and affected jobs before saving changes. |
| ADMIN-03 | Announcements & features | Preview an announcement and control creation of new leagues without interrupting existing ones. |
| ADMIN-04 | Reports & appeals | Review a case, record a reason and send each person their own decision. |
| ADMIN-05 | Activity | Review who changed what, when and whether it succeeded. Exclude credentials and unrelated listening data. |

Check access on the server for every read and change. If access expires, clear privileged content, return to personal Settings and explain why. Keep backups and deployments in [GitHub Actions](../how-to/github-actions.md).

## Feature destinations

| ID | Destination | Details and return path |
| --- | --- | --- |
| STATS-01 | Songs, Artists and Genres | Start on Songs. Give the first result a larger cover and title in its normal list position below search. Keep the period and date across tabs. Open the trend and values in a sheet on mobile or beside the list on desktop. |
| STATS-02 | Calendar and comparison | Select actual saved dates. Explain when a second date is missing. Return to the same filtered list. |
| HISTORY-01 | Listening history | Keep the plays in the main column and a small date picker to the side on desktop. Use a short date strip on mobile. Search or jump to a day, open play details and return to the same time. Mark gaps. |
| LIBRARY-01 | Playlists | Show tiles in Normal and rows in Compact on both devices. Keep the active ownership filter visible across view changes. Search, filter ownership and open favourite tracks or a playlist. Keep the selection on return. |
| LIBRARY-02 | Playlist details | Songs, Artists, Albums and Analysis share one header. Start a copy, comparison or share from the selected playlist. |
| FRIENDS-01 | Friends and requests | Show requests before contacts on mobile. Put contacts and their actions on the left and requests on the right on desktop. Place Add friend beside the contact count in the list header with a full touch target. Invite, respond, open a friend and manage contact. Explain what happens to separate shares. |
| SHARE-01 | Private sharing | Put requests awaiting a response above active access. Group access by person and show who shares what with whom. Manage sent, received and pending access. Review an invitation before accepting. Confirm revocation. |
| COMPARE-01 | Compare playlists | Show both sources side by side above the results on mobile. Keep both visible while filtering. Choose sources, review visibility, confirm the result and save a copy. Ask again after relevant changes. |
| LEAGUE-01 | Leagues and invitations | Start with the current week, next reset and song choice. Show other members’ active recommendations and the top three on a podium before other leagues. On desktop put the podium on the left and recommendations on the right. On mobile show recommendations first. Include the song, artist, recommender and expiry. Keep the full standings accessible from the preview. Create or join, review membership and open the current week. |
| LEAGUE-02 | League details | Pick a song, inspect standings, manage membership or leave. See [league rules](song-league.md). |

Use [feature requirements](features.md) for detailed behaviour. For every applicable destination cover loading, empty data, no search results, offline data with its date, unavailable permissions, expired access and recovery. Keep the last usable content where permitted. Never display a missing result as zero.
