# Platform requirements

Use one Dioxus interface for the planned apps and website. Check every target early. Start hands-on testing with Android, Linux x86-64 and the web. These priorities describe test order, not verified support.

| Target | Architecture | What to check on the target |
| --- | --- | --- |
| Android | ARM64 | Browser login, return to the app, system back, keyboard and notification permissions |
| Linux | x86-64 and ARM64 | AppImage and Flatpak installation, browser callback and desktop integration |
| Website and PWA | WebAssembly | Chrome, Firefox and Safari, browser storage, install, update and Web Push |
| Windows | x86-64 and ARM64 | Installation, callback registration, credential storage and notifications |
| iOS | ARM64 | Safe areas, back gesture, sign-in return, device signing and notifications |
| macOS | ARM64 | Installation, signing, browser callback and credential storage |

## Shared or native?

- Build buttons, forms, search, lists, navigation, dialogs and charts with the same Dioxus components and [colour scheme](../explanation/design.md). Let the layout respond to available space.
- Use platform services for the system browser, app links, credential storage, sharing, clipboard, file selection and notifications. Use browser capabilities on the web and explain when an action is unavailable.
- Route system back, browser back and the in-app back button through the same navigation state. Close a dialog before leaving the screen underneath it.
- Test permission denial, missing system services, keyboard navigation, large text and screen readers on the actual target. A successful build alone cannot verify these behaviours.

## Website and services

Host the website on Linux. Keep personal data and authenticated responses outside the cache used for the app shell. Show the timestamp of any permitted offline data. Handle cleared browser storage by offering setup again. The exact offline startup and update strategy remains open.

The [optional server](../explanation/backend.md) runs separately. Plan [notifications](notifications.md) per platform, including Web Push independently of native iOS distribution.
