# Notifications

Notifications are planned for native apps and the website/PWA, including unscheduled events such as friend requests. The PWA notification path must work independently of native iOS distribution.

## Notification controls

Use a single shared bell button at the right of the page title on every feature that offers alerts. Keep it visually secondary with a full touch target, keyboard focus and a label such as “Friends notifications, muted on this device”. Use a crossed bell for muted alerts. Hide the bell when there are no events to configure.

### Quick change on a feature page

- Open a bottom sheet on mobile or a popover on desktop. Opening it never changes a setting or requests permission.
- Name the affected feature and device. Show **Alerts for Friends**, for example, with a single switch and **All notification settings**. The switch affects Friends on this device across its pages.
- Turning the switch off mutes the feature and remembers its individual choices. Turning it back on restores them. If none were selected, open the event list and let the user choose.
- Link directly to the same group in **Settings → Notifications**. Closing the panel or returning from Settings preserves the page, selection, scroll position and focus.

### Detailed settings

Start with **Push on this device** and its permission status. Then group event switches by feature. Only show events available to the current account.

| Feature | Example choices |
| --- | --- |
| Stats & History | Collection failed, Spotify needs reconnecting |
| Playlists | An opted-in copy could not update |
| Friends | New request, request accepted |
| Private Sharing | New invitation, access requested, access ended |
| Compare playlists | Invitation, selection changed, result ready |
| Song League | Invitation, new round, pick reminder, results |
| Admin settings | Failed jobs and service alerts for authorised administrators |

Keep push off initially. Deliver only when the device, feature and event are enabled, permission is granted and access is still valid. Muting a feature preserves the event choices. The last event switched off leaves the feature silent. Both entry points read and update the same preferences.

If device push is off, show “Push is off on this device” with a link to enable it. Ask for system permission only after a deliberate enable action. If denied, link to system settings. If unsupported or a subscription needs repair, explain the next step. Avoid repeated permission prompts. Leave other devices, pending actions, collection schedules and sharing permissions unchanged.

## Delivery and privacy

- Use an optional online service to record social events and send remote notifications. Local-only use remains available without it.
- Keep a durable event record with the originating feature so users can find missed events there. Push is a delivery signal, not the only copy of an event. Retention and delivery ownership are not decided yet.
- Register each device or browser subscription only after user consent. Store only the subscription data needed, remove it on sign-out or opt-out where appropriate, and do not include sensitive data in notification payloads.
- Delivery and timing depend on the operating system and push providers.

## Platforms

- **iOS and macOS:** evaluate APNs for native remote notifications and OS APIs for local notifications. Set up signing, push entitlements, credentials, and distribution. Test native integration with Dioxus.
- **Android:** evaluate Firebase Cloud Messaging for native remote notifications and Android APIs for display. A Firebase project, app registration, permissions, and device tokens would be needed. The provider is not selected yet.
- **Windows:** evaluate Windows App SDK notifications and WNS. Azure/Entra app registration is needed; background delivery typically requires package identity. Test both required CPU architectures and the chosen packaging.
- **Linux:** use the desktop notification service for native display. Evaluate a user-controlled background process for remote events when the UI is closed. Delivery cannot be promised while no process is running. Test AppImage and Flatpak permissions and startup behavior.
- **Website/PWA:** support standards-based Web Push with HTTPS, per-device subscriptions, and notification permission. On iOS/iPadOS, the PWA must be added to the Home Screen.

## Open choices

- Which service detects events and sends notifications, and whether it needs the optional backend.
- Which notification libraries and providers to use.
- Notification retention and delivery ownership.

## Pending actions

Keep pending decisions in their own features without a separate inbox. Show a number on each feature with items awaiting the user's response. For example, a friend request counts under Friends, a request to see Stats under Sharing and a league invitation under Song League. On mobile, recalculate after each shortcut change. More sums only the hidden destinations and shows their individual counts inside the menu.

Count each pending item once. Opening the page or muting alerts keeps the count. Update it after a response, withdrawal or expiry, including changes on another device. Hide zero counts and include the count in the accessible name. Open requests and decisions in the relevant feature. Explain expired links there.
