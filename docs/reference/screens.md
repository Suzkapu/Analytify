# Screens and navigation

Planned screen map. An ID identifies a destination or a reusable panel. Loading, errors and expanded rows are states of that destination. Use the same ID in a design review and a [workflow test](../how-to/test.md#replay-every-workflow).

## First visit

See [startup and session restoration](startup.md) for the transition into the first screen.

**Login → Connect Spotify → Stats** is the shortest path. Show Login first on a new device or after sign-out. Someone with a valid session can go straight to Stats or back to the invitation they opened.

| ID | What the user sees | What happens next |
| --- | --- | --- |
| LOGIN-01 | Analytify, one sentence about the app, **Connect Spotify**, **Appearance** and **Legal & Privacy** | Connect opens setup if needed. Offer Continue on another device as a secondary route. The other actions return to the same login screen. |
| LOGIN-02 | Full setup page with registered return address, Copy, dashboard link and client ID | Explain invalid input inline. Preserve the draft during help, browser visits and appearance changes. |
| LOGIN-03 | Access summary and agreement **inside LOGIN-02** | Continue to Spotify from the same page. On cancellation offer retry. On success save the configuration and open the intended destination. |
| LOGIN-04 | Restoring the session or **Reconnect Spotify** | Keep personal content hidden until the account is verified. Allow changing the connection. |

Use the same Appearance panel as in Settings. Preview palette and background immediately on a sample ranking. **Apply** keeps both on this device. **Cancel** or Back restores the previous pair. Start with Spotify + Dark. The user can skip this entirely. There is no separate welcome or theme step.

| ID | Alternative entry | Return path |
| --- | --- | --- |
| LOGIN-05 | Continue on another device from Login or setup | Use [QR or PIN and trusted-device approval](startup.md#link-another-device). On expiry, retry or return to ordinary setup with the draft intact. |
| LOGIN-06 | Add account from Login or Settings → Account & connections | Reuse setup and Spotify authorisation. On cancellation keep the original account and destination. After success explicitly select the verified account before loading its data. |

## Mobile and desktop

Apply the [shared tile or list preference](../explanation/design.md#compact-mode) on every screen with repeated items. Use available space to choose the layout. A narrow desktop window can use the mobile navigation. Do not lose the current page, search, selected date or unsaved choices during a resize.

| Area | Mobile and narrow windows | Desktop and wide windows |
| --- | --- | --- |
| Main navigation | Default floating bottom bar with labelled Stats, History, Playlists, Friends and More. More lists the remaining destinations. | Fixed top bar with the wordmark, centred tabs and Settings at the right. Show all available tabs when they fit. |
| Header | Top-left menu opens the full navigation sheet. Use one × at top right. Centre the wordmark and keep Settings reachable. | Use only the top bar. When space runs out, anchor overflow to its trigger, then switch to narrow navigation. |
| Settings | Open a category as a page. | Show the category list beside its details when both fit. |
| Feature notifications | Quiet bell at the right of the page title. Open a bottom sheet. | Same bell in the page header. Open a popover anchored to it. |
| Back | Replace the top-left menu with Back on deeper pages, below the safe area. Dismiss a sheet first. On the website that needs `CloseWatcher`. In older browsers without it, Back leaves the page. | Place Back at the far left on the top bar baseline, including setup. Escape dismisses the active layer. Browser and in-app Back follow the same history. A page that was opened directly leads to the one above it instead. |

In **Settings → Navigation**, rearrange desktop tabs and choose and order the mobile shortcuts. Show remaining mobile destinations in More. Keep the full menu available from the top left. Recompute pending counts after moves and offer Restore defaults. Customisation lives inside Settings.

Use one heading row with View and the feature bell in a stable order. On desktop, slide short menus out from the control, over the list or pushing it down. Keep longer edits in the page. Reserve centred dialogs for decisions that must interrupt work. On phones use a short sheet for contextual choices and a page for setup. Never put Back in the middle of a form. Keep the originating title visible when drilling down.

Highlight the current destination, including More when it contains the open feature. Give icon controls accessible names. Hide unreleased destinations and empty menus. Keep the last row clear of the keyboard, safe areas and bottom bar. Show [pending counts](notifications.md#pending-actions) on the relevant destinations.

## Settings

Group categories under **This device** (Appearance, Navigation, Accessibility), **Account & services** (Account & connections, Sync & automatic collection, Notifications, Privacy & data) and **Information & administration** (Legal & privacy and, for administrators, Admin settings). Link to the public legal topics from Login as well. Group those topics under Data & rights and About Analytify. Keep source code and licences together under About Analytify. Use the same [adaptive tile layout](../explanation/design.md#compact-mode) for both screens.

Open **Settings** from the labelled gear or profile. Show the category name, a short description and a useful current value. For example, “Appearance · Iris, Dark” and “Notifications · Off on this device”. Keep the same categories and order on both layouts. A direct link opens the requested category. Back returns to the originating screen.

| ID | Category | What belongs here |
| --- | --- | --- |
| SET-01 | Account & connections | Reconnect, change client ID, add or switch Spotify accounts, optional Analytify account, [link or remove devices](startup.md#link-another-device) and sign-out |
| SET-02 | Appearance | Palette and background preview, global density, cards per row on a phone, highlight of the first place in Stats, layout by feature, [Stats comparison defaults](features.md#dates-and-defaults). Share the theme preview with Login. |
| SET-09 | Navigation | What is in the bottom bar on phones, order of the bar and of the tabs in wide windows, restore defaults |
| SET-03 | Accessibility | Text size preview, reduced motion, reduced transparency and system preferences. Keep essential keyboard and screen reader support available by default. |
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
| STATS-01 | Songs, Artists and Genres | Start with Songs and no selection. Give first place a larger cover in its usual position, unless the highlight is switched off. Selecting a title opens details. Select it again to return to the full ranking. |
| STATS-02 | Calendar and comparison | Start with comparison off unless configured. Use [one calendar](features.md#dates-and-defaults) for one or two saved dates. Keep the same filtered list. |
| HISTORY-01 | Listening history | Keep the short date strip on mobile. On desktop group Refresh, [Sync now](features.md#history) with its status, View and the bell beside the heading. Move dates into the toolbar above the plays. Offer full width, centred or two columns. Open a song for its play count and return to the same time. Mark gaps. |
| LIBRARY-01 | Playlists | Show tiles in Normal and rows in Compact on both devices. Keep the active ownership filter visible across view changes. Search, filter ownership and open favourite tracks or a playlist. Keep the selection on return. Offer View beside the bell on both phone and desktop. |
| LIBRARY-02 | Playlist details | Songs, Artists, Albums and Analysis share one header. Start a copy, comparison or share from the selected playlist. |
| FRIENDS-01 | Friends and requests | Requests first on mobile, beside contacts on desktop. Keep Add friend small beside the contact count with a full touch target. Respond, open a friend and manage contact. Explain the effect on separate shares. |
| SHARE-01 | Private sharing | Put Share and Request beside the heading, View and bell. Wrap on narrow screens. Show pending decisions first, then active access grouped by person. Review before accepting and confirm revocation. |
| COMPARE-01 | Compare playlists | For solo comparison keep the two source cards together above the songs. Use the [visual source selector](features.md#on-your-own) and optional manual selection. Reconfirm group changes. |
| COMPARE-02 | Build manually | Open from results, adjust a private draft, preview and apply or cancel back to the same results. |
| COMPARE-03 | Group waiting room | Show connection and readiness per participant. Keep sources private. Reveal only the confirmed result once everyone is ready. |
| LEAGUE-01 | Leagues and invitations | Open the [preferred league](song-league.md#opening-song-league) with week, reset and pick. Recommendations first, standings next. Open the full table from the podium. Switch leagues below. |
| LEAGUE-02 | League details | Pick a song, inspect standings, manage membership or leave. See [league rules](song-league.md). |

Friends and Sharing use cards in Normal and rows in Compact. After the last pending decision, remove its section and let the collection reclaim the width using the chosen layout. Keep focus on the next useful action.

Use [feature requirements](features.md) for detailed behaviour. For every applicable destination cover loading, empty data, no search results, offline data with its date, unavailable permissions, expired access and recovery. Keep the last usable content where permitted. Never display a missing result as zero.
