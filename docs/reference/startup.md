# Startup, logo and login

This is the planned flow from opening Analytify to the first usable screen. The motion studies end with the charged **A** in the centre. The move into the interface is planned for a later design pass.

## What happens while the app loads?

Read the saved appearance and motion preferences first. Use Spotify + Dark on a new device. Start restoring the session and resolving the destination while the logo is visible. Carry through a pending invitation or interrupted action. Keep personal content hidden until the account check succeeds.

The app can open the destination as soon as it is ready. A quick start can skip part or all of the effect. A slow start gets a steady logo and a plain status such as “Checking your account…”. A failed check leads to an explanation and a retry or reconnect action. Never leave someone waiting behind the logo for a decision they need to make.

## How does the A light up?

Use the [standalone A](../assets/brand/symbol.svg). The open line through the A represents a change in ranking. It gives the bolt a route through the mark. The equaliser bars connect that movement to music.

| Moment in the study | What to show |
| --- | --- |
| Opening | Centre a large A on the neutral theme background. Leave enough space above and below for the strike. A few faint accent dots drift behind it. |
| Around 0.5 s | A single branched bolt appears almost instantly from above. It crosses the gap in the A and lands about one third of the way across the bottom. Adjust the angle to the aspect ratio. |
| Impact | Light follows the bolt, its branches and the contact point. The upper branches fade first. Leave a short afterglow near the bottom. Keep distant parts of the screen dark. |
| First 80 ms after impact | Launch equaliser bars from the bottom. Start at the strike and spread outwards. Vary their heights and let them settle slowly with damping. |
| First half-second after impact | Start a bright trace at the gap and run it once around both parts of the A. Keep the inside edges visible and the gap open. |
| Waiting | Keep a thin, steady neon outline as the bars settle. Hold the charged A until the destination is ready. Play the strike only once per cold start. |

These timings describe the 2.7-second previews. They set no minimum loading time. On resume or return from Spotify, continue the existing task. With reduced motion or reduced flashing, use a static A and open the destination directly.

### Colour and motion references

Use the active accent for the A, bolt, branches, edge, impact light, bars and dots. Derive brighter tints for the hot core and darker shades for the bars from that accent. Keep those colours in the shared scheme. The repository artwork uses the default green. In the app, use the accent for the current palette and background.

| Figma reference | Accent in preview | Mobile | Desktop |
| --- | --- | --- | --- |
| [Spotify](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=76-191) | `#1ED760` | [Portrait](../assets/brand/startup/spotify-mobile.mp4) | [Landscape](../assets/brand/startup/spotify-desktop.mp4) |
| [Iris](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=76-191) | `#BA90FF` | [Portrait](../assets/brand/startup/iris-mobile.mp4) | [Landscape](../assets/brand/startup/iris-desktop.mp4) |

The Iris clip uses the earlier violet. The current Dark accent in Foundations is `#CCADFF`.

Each clip contains one bright lightning strike. The table above describes the sequence without playback. The videos are visual references. Resolve the colours from the theme at runtime so a palette change never needs another video.

## Where will the logo go?

Once the destination has a measured layout, shrink and slide the same A into its actual position. Use the first letter of the [wordmark](../assets/brand/wordmark.svg) as the target. Reveal “nalytify” beside it, settle the glow and show one complete wordmark. Keep decorative motion out of keyboard focus and the screen reader’s reading order.

| Destination | Planned landing position |
| --- | --- |
| Login or reconnect | The A in the centred login wordmark |
| Signed in on a wide window | The A on the left of the top bar |
| Signed in on a narrow window | The A in the centred mobile header |
| Invitation or resumed action | The header of the screen that owns the action |

If the window changes size before the move, use the new layout. If the target disappears or the user requests less motion, show the final screen directly. Keep the first action available and avoid showing a second A.

## How do I sign in?

1. **Login** is the first interactive screen on a new device or after sign-out. Show the wordmark, one sentence about the app, **Connect Spotify**, **Appearance** and **Legal & Privacy**. Show public information without requiring a session.
2. **Appearance** opens the same controls as Settings. Preview the palette and background with sample data. Apply saves the choice on this device. Cancel or Back restores the previous appearance. Return to the draft setup if one was open.
3. **Connect Spotify** uses the saved client ID when available. Otherwise show the callback address for this platform, a copy action, registration help and a field for the user's own Spotify application ID. Explain invalid input beside the field. Keep the draft during help and legal views. Never request a client secret.
4. **Review access** explains the terms, privacy information and permissions needed for the current task. Request playlist write access when someone chooses to save a playlist. Spotify hosts sign-in and consent. Use the planned PKCE flow and return to the same task.
5. **Verify the return** before displaying personal data. Save the working client ID locally after success and store session credentials separately. When continuing on another device, check that the Spotify account matches before replacing the connection.
6. **Open Stats** on Songs, four weeks, latest available ranking. A pending invitation or interrupted action takes precedence. Check that the item is still available and ask before accepting it. Show an expired invitation in its own feature.
7. **Online features** can ask for an Analytify account when needed. Keep sync and automatic collection separate and off until each is enabled. Explain what will leave the device before the first upload.

### Returning, cancelling and signing out

| Situation | Expected result |
| --- | --- |
| Valid session | Verify the account, then open the intended screen directly. |
| Cancelled Spotify sign-in | Return to Login with the chosen appearance and draft intact. Let the user retry. |
| Expired or revoked access | Offer Reconnect with the saved ID and an option to change the connection. |
| Network error during verification | Explain the failed check and offer retry. Keep the saved configuration and protect private content. |
| Account changed | Keep the previous account’s data separate. Recheck access to the pending action. |
| Sign out | End the session and unregister this device for personal notifications. Keep the theme and client ID. **Remove connection settings** clears the saved ID on this device. |

See the [screen IDs](screens.md#first-visit), [provider checks before public distribution](../explanation/decisions/README.md#which-data-can-we-use) and [workflow tests](../how-to/test.md#feature-walkthroughs).
