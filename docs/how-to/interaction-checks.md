# Review the planned interactions

Use these scenarios with the [screen map](../reference/screens.md) and [project plan](../explanation/project-plan.md). They are acceptance criteria for future reviews. Record the build or sketch, device, width, input method, settings, expected result and actual result. A picture can establish placement. Keyboard, persistence, network and security checks need a working build.

## Does it feel like one app?

Start at 402 × 874 and 1320 × 944. Resize through the point where two columns collapse. Repeat with long German labels and enlarged text.

1. Open Login, Stats, History, Playlists and Friends in turn. Compare the top-left Back position, heading baseline, View, bell and focus order. Check that the open menu stays attached to its trigger on desktop. On mobile close the full menu at the top right and dismiss a detail sheet with Back.
2. Start in Normal. Set Friends to Compact from its header and Playlists to two columns in Settings. Change the global default twice. Friends stays a list. Playlists keeps its width choice even when it must temporarily stack. Reset Friends to inherit. Reopen on this device and verify the same choices.
3. Move League onto the mobile bar and Friends into More with one pending item each. More counts only Friends. Move both tabs on desktop. Check that the current feature, its count and every destination remain reachable. Restore default order.
4. Open a cover with touch and keyboard. Only the matching Spotify destination opens. Return and choose the title. Only the local details open. Repeat for an album, artist, playlist and permitted profile. Check a placeholder has no false link.
5. Compare adjacent groups with two and four tiles. Replace one group with three. Check the tall tile, next heading alignment, tab order and natural stacking. Repeat after hiding Admin settings.

## Glass and palette review

Cross Spotify, Evergreen, Ember, Ocean and Iris with Light, Ash, Dark and Onyx. Start on Login and repeat on a dense ranking, a calendar, a chart and an open sheet. Check both densities where supported.

- Compare the same frame before and after each palette change. The logo, rim, selected segment, hover border, chart marker and focus ring must belong to the same scheme. Check that inactive elements stay quieter than the main action.
- Move the brightest dot behind the faintest label. Scroll artwork under the toolbar. Measure the final composite at its worst position against the [contrast targets](../explanation/design.md#appearance). Include pressed, selected and keyboard-focused states. Record the failing pair and surface. Fix the role centrally and repeat all affected combinations.
- Disable transparency and motion separately and together. Check the active tab, previous genre value, selection and focus without blur, movement or colour alone. Verify that controls stay distinct without giving every row its own glass layer.

## Feature walkthroughs

| Try this | Expected result |
| --- | --- |
| Copy the setup callback, leave for the dashboard, paste the ID, open the terms and return. Cancel Spotify and retry. | Draft survives. One inline agreement path. After successful setup, reconnect with the saved ID without pairing. |
| Select rank 87 after searching. Switch to another song, then clear it. Resize while open. | Initially no selection. Desktop narrows the ranking only while needed. Mobile shows a sheet. Return to the same filter, item and scroll position. |
| Save four-week lists on 7 and 14 May, plus a six-month list on 10 May. Compare 14 May with 7 May. | Only matching periods are selectable. A move from 18 to 6 is up 12. Earlier ranks are in details. Turn comparison off and reopen. Test the optional default with a missing target date. |
| Use Pop + Rock, Pop and a confirmed untagged artist. Then simulate a missing response. | Proposed shares are 50%, 17%, 33%. Filter to Pop and check Other is 50%. A missing response leaves the result incomplete. Hover, focus or tap for the earlier numeric value. |
| Record two plays of the same song. Refresh twice and compare against a day with a gap. | Two events and two timestamps remain. The count describes coverage. No zero is invented for the gap. |
| Filter playlists, sort by song count and undo a manual move. Open an artist, exclude guest appearances and return. | Unknown counts remain last. The song list matches the count. Tab, search, ownership and scroll position survive. |
| Show a friend QR and share a link. Resolve the last request in Friends and then in Sharing. | One share action. The pending section disappears and live content takes the available width. |
| Compare Morning containing X, Y, Y with Night containing Y, Z. Select each region, edit manually and cancel. | Common Y, Morning alone X, Night alone Z, union X/Y/Z. Cancel restores the prior selection. Saving a subset leaves both sources unchanged. |
| Change a participant after everyone confirmed a room. | Old results disappear. Only readiness is visible until everyone confirms again. |
| Join two leagues, star the newer one, switch temporarily and reopen. Leave the favourite. | Recommendations precede the podium. The star determines reopening. Leaving falls back to the earliest remaining membership. An invitation never resets the favourite. |

## Transitions that are easy to miss

Use the [screen IDs](../reference/screens.md) for both layouts. These cases describe expected behaviour and still need execution.

| Case | Action and result |
| --- | --- |
| LOGIN-01 · cold start | Check the strike at portrait and landscape extremes. No bars before impact. By the first rising bar the upper bolt is gone. The lower glow and charged outline follow the palette. Resume skips the effect. |
| LOGIN-05 · handoff | Start from Login and again from setup. Expire the PIN during a browser switch. Ordinary sign-in remains available and no private data has moved. |
| LOGIN-06 · second account | Cancel adding an account from Settings. Then succeed and switch while a previous refresh is pending. Cancellation preserves the original destination. Switching exposes only the verified account's data. |
| STATS-02 · default comparison | Try off, previous capture, week and month. Reopen after each choice. Change period and category with one endpoint missing. The same calendar marks available days and asks before substituting a capture. |
| HISTORY-01 · manual sync | Enable ranking sync alone. Refresh History and confirm no play upload. Include History explicitly, request Sync now and interrupt it. Retry from the same day. Check one copy per play and no change to automatic collection. |
| FRIENDS-01 and SHARE-01 · last request | Accept locally, decline on another device or let the final request expire. Check the pending section and badge disappear together. The collection expands in the saved layout and the next action stays focused. Repeat with alerts muted. |
| COMPARE-02 and COMPARE-03 · private selection | Disconnect one participant before confirmation. Verify that even the response payload hides private sources. Rejoin, confirm and customise a private copy. Change a source on another device. The result and draft become unavailable until fresh confirmation. Never send the draft to the group. |
| LEAGUE-01 · scoring | Open the starred league, follow an invitation and return. Confirm the favourite persists and only eligible [ranking evidence](../reference/song-league.md) changes the score. No voting step appears. |

## Across devices and failures

Run the four [service combinations](../explanation/project-plan.md#which-data-moves) with one account on two devices and an unrelated account as an isolation check. Inspect requests and stored records alongside the UI.

- Start locally with optional services off. Verify no optional registration, upload or job. Authorise rankings alone. Listening history stays local. Turn off sync while a transfer is waiting and check cancellation.
- Try a wrong pairing code, mismatched account, rejected approval, expired link and concurrent redemption. Check that one approved request can create at most one session and that no token appears in diagnostics.
- Drop the response after a successful upload. Retry and check one saved result. Stop a running collection before publication. Reopen a stale device after deletion. Verify no duplicate, withdrawn result or restored deleted record.
- Block a recipient while a read is in flight. Switch accounts with a ranking request pending. No late response can repopulate restricted views. Verify that the next safe action still works.

## Find layout failures between reference sizes

For each [supported target](../reference/platform-support.md), exercise the same workflow in the smallest practical window, portrait, landscape and a wide view where available. Include tablet split view, foldable posture, a short laptop window, 4:3 and ultrawide desktops. Sweep widths continuously. Record where controls wrap, navigation changes or details collapse. Test just below, at and above each boundary with both densities, long translations and keyboard visible.

Check 200% text and web reflow at 320 CSS pixels, including 1280 at 400% browser zoom. Check for overlap, lost actions and unnecessary two-axis scrolling. Try opening a track during resize. Verify one request, one active detail and the same return anchor. Measure [drawing costs](../explanation/design.md#drawing-the-interface) and record actual device and renderer separately from emulation. Attach failures and retests to the [versioned review](../../CONTRIBUTING.md#versioned-ux-review).
