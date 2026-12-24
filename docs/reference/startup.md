# Startup, logo and login

This is the planned flow from opening Analytify to the first usable screen. The motion studies end with the charged **A** in the centre. The app then moves it into the name.

## What happens while the app loads?

Read the saved appearance and motion preferences first. Use Spotify + Dark on a new device. The app saves the colours of the next start beside the preferences. On the website a small script in the head of the page applies them before anything shows. The installed apps write them into the page. Android draws its own launch screen before that and always uses the dark page. Start restoring the session and resolving the destination while the logo is visible. Carry through a pending invitation or interrupted action. Keep personal content hidden until the account check succeeds.

The app can open the destination as soon as it is ready. On the website, a quick start can skip part or all of the effect. An installed app is ready within a moment, so it plays the strike to its end, about 1.7 seconds. The A flies into the name in the last half second while the page appears. A slow start gets a steady logo and a plain status such as “Checking your account…”. A failed check leads to an explanation and a retry or reconnect action. Never leave someone waiting behind the logo for a decision they need to make.

## How does the A light up?

Use the [standalone A](../assets/brand/symbol.svg). The open line through the A represents a change in ranking. It gives the bolt a route through the mark. The equaliser bars connect that movement to music.

| Moment in the study | What to show |
| --- | --- |
| Opening | Centre a large A on the neutral theme background. Leave enough space above and below for the strike. A few faint accent dots drift behind it. |
| Around 0.5 s | A single branched bolt appears almost instantly from above. It crosses the gap in the A and lands about one third of the way across the bottom. Adjust the angle to the aspect ratio. Span the full height on both layouts and keep the entry and impact away from the side edges. |
| Impact | Light follows the bolt, its branches and the contact point. Clear the upper half of the bolt before any bars appear. Keep the lower strike visible through their launch. Leave a short afterglow near the bottom. Keep distant parts of the screen dark. |
| First 80 ms after impact | Launch equaliser bars from the bottom. Start at the strike and spread outwards. Vary their heights and let them settle slowly with damping. |
| First half-second after impact | Start a bright trace at the gap and run it once around both parts of the A. Keep the inside edges visible and the gap open. |
| Waiting | Keep a thin, steady neon outline as the bars settle. Hold the charged A until the destination is ready. Play the strike only once per cold start. |

These timings describe the 2.7-second previews. They set no minimum loading time for the website. On resume or return from Spotify, continue the existing task. With reduced motion or reduced flashing, use a static A and open the destination directly.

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

The first name that the app draws takes over the A. On the website the page already works during the flight, and the A stops no click. A page without a name, such as the setup, or a start that took too long shows without the flight. If the window changes size before the move, use the new layout. If the target disappears or the user requests less motion, show the final screen directly. Keep the first action available and avoid showing a second A.

## How do I sign in?

1. **Login** is the first interactive screen on a new device or after sign-out. Show the wordmark, one sentence about the app, **Connect Spotify**, **Appearance** and **Legal & Privacy**. Show public information without requiring a session.
2. **Appearance** opens the same controls as Settings. Preview the palette and background with sample data. Apply saves the choice on this device. Cancel or Back restores the previous appearance. Return to the draft setup if one was open.
3. **Connect Spotify** reuses a saved ID. Otherwise open a full page with Back at the top left. Link to the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard). Show the fixed, read-only [registered callback](https://developer.spotify.com/documentation/web-api/concepts/redirect_uri) for this target with Copy on the right. Explain how to register it, save it and paste the client ID. Show copy feedback and errors inline. Keep the draft across browser switches, help, legal views and resume. Never request a secret.
4. **Continue from setup** after the inline permissions summary and [agreement action](privacy.md#do-we-need-an-agreement-control). Ask for write access only when saving a playlist. Use PKCE and Spotify-hosted sign-in and consent. A regular reconnect with a valid ID and current agreement goes directly to Spotify without entering a username or pairing PIN.
5. **Verify the return** before displaying personal data. Save the working client ID locally after success and store session credentials separately. When continuing on another device, check that the Spotify account matches before replacing the connection.
6. **Open Stats** on Songs, four weeks, latest available ranking without a selected song. A pending invitation or interrupted action takes precedence. Check availability and ask before accepting. Show an expired invitation in its own feature.
7. **Online features** can ask for an Analytify account when needed. How people sign in to that account is still open. Keep sync and automatic collection separate and off until each is enabled. Explain what will leave the device before the first upload.

### Returning, cancelling and signing out

| Situation | Expected result |
| --- | --- |
| Valid session | Verify the account, then open the intended screen directly. |
| Cancelled Spotify sign-in | Return to Login with the chosen appearance and draft intact. Let the user retry. |
| Expired or revoked access | This happens at the latest [six months after authorisation](https://developer.spotify.com/documentation/web-api/tutorials/refreshing-tokens). Offer Reconnect with the saved ID and an option to change the connection. |
| Network error during verification | Explain the failed check and offer retry. Keep the saved configuration and protect private content. |
| Account changed | Keep the previous account’s data separate. Recheck access to the pending action. |
| Sign out | End the session and unregister this device for personal notifications. Keep the theme and client ID. **Remove connection settings** clears the saved ID on this device. |

See the [screen IDs](screens.md#first-visit), [provider checks before public distribution](../explanation/decisions/README.md#which-data-can-we-use) and [workflow tests](../how-to/test.md#feature-walkthroughs).

## Link another device

This is an optional shortcut for an existing signed-in installation. It needs the service. Ordinary Spotify reconnect uses the saved client ID and the provider's sign-in flow without a pairing PIN. A local-only user can set up each device separately.

1. On the trusted device open **Settings → Account & connections → Connected devices → Add device**. Require a current verified session. The server creates a short-lived, single-use pairing challenge. Show the QR code, a manual PIN, expiry and Cancel.
2. On the new device choose **Continue on another device** from Login or setup. Scan the code or enter the Spotify username and the server-issued PIN. Treat the username as a lookup hint. Support the scan path if a usable username is unavailable. A display name, a QR scan or knowledge of the PIN alone never authenticates anyone.
3. Bind the pending request to the new installation and its private session. Show a short matching phrase on both devices, the requesting device and exactly what will be linked. Require explicit approval on the original device. Reject unfamiliar requests. Opening a link alone must not approve it.
4. After approval, redeem a one-time grant on that requesting device only. Verify the provider account through Spotify's own authorisation on the new device before associating private data or replacing an existing connection. Keep a working connection intact on mismatch. Never transport a Spotify password, client secret, session or refresh token in either code.
5. Show the newly linked device and let the owner revoke it. Linking grants no personal sync, background collection, sharing or notifications. Offer those separately.

### Failure and abuse cases

- Generate both references on the server with a secure random source. Use an opaque high-entropy QR reference. Keep short manual codes bound to one purpose and transaction. Limit attempts per challenge, account, requesting device and network. Apply a service-wide budget. Use generic responses for unknown names and invalid codes.
- Expire outstanding requests promptly. Reissuing, rejecting, signing out or removing access invalidates the old challenge. Atomically consume the approved grant once. Two devices racing to redeem it cannot both succeed. Suppress codes from logs, analytics, notifications and referrer data.
- Return from the camera, help or browser to the same setup state. Resume only a valid pending transaction. Clear expired secrets. After an outage offer ordinary Spotify setup. Do not retry approval automatically.
- Before enabling pairing, decide the exact validity window, attempt limits, reauthentication policy, permitted account identifier and what setup metadata the provider allows to travel. Test enumeration, replay, swapped devices, expired grants, denial and loss of the trusted device.

Use the threat guidance in [RFC 8628 §5](https://www.rfc-editor.org/rfc/rfc8628.html#section-5) for short codes and device verification. This is a proposed Analytify flow. It assumes no Spotify device-grant support. For the provider round trip follow [OAuth security guidance](https://www.rfc-editor.org/rfc/rfc9700.html#section-2.1.1) and [Spotify PKCE](https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow). Bind state and a fresh PKCE challenge to the initiating session. Reject mismatched or replayed callbacks and use only a registered return destination.
