# Platform requirements

Use one Dioxus interface for the planned apps and website. Windows, Linux, web and Android come first. iOS and macOS follow later. The stages describe plans, not verified support.

| Target | Stage | Architecture | What to check on the target |
| --- | --- | --- | --- |
| Android | First | ARM64 | Browser login, return to the app, system back, keyboard and notification permissions |
| Linux | First | x86-64 and ARM64, each as AppImage and Debian package. Flatpak later | Installation, browser callback and desktop integration |
| Website and PWA | First | WebAssembly | Chrome, Firefox and Safari, browser storage, install, update and Web Push |
| Windows | First | x86-64. ARM64 by 0.8.0 | Installation, callback registration, credential storage and notifications |
| iOS | Later | ARM64 | Safe areas, back gesture, sign-in return, device signing and notifications |
| macOS | Later | ARM64 | Installation, signing, browser callback and credential storage |

The first packages are web, Android ARM64, Windows x86-64 and Linux x86-64 and ARM64 as AppImage and Debian package. Previews for all of them are published. GitHub starts the Linux app on both processors, but nobody has tried it on a real ARM64 computer yet. Dioxus 0.7 bundles AppImage, deb and rpm. Flatpak needs separate packaging. Safari stays in the web checks because people with an iPhone or Mac use the website first. Safari can delete a website's saved data after seven days of Safari use without an interaction with that site. Apps added to the Home Screen are exempt. Explain this on the web and offer the export from roadmap step 4.

## Shared or native?

- Build buttons, forms, search, lists, navigation, dialogs and charts with the same Dioxus components and [colour scheme](../explanation/design.md). Let the layout respond to available space.
- Use platform services for the system browser, app links, credential storage, sharing, clipboard, file selection and notifications. Use browser capabilities on the web and explain when an action is unavailable.
- Route system back, browser back and the in-app back button through the same navigation state. Close a dialog before leaving the screen underneath it.
- Test permission denial, missing system services, keyboard navigation, large text and screen readers on the actual target. A successful build alone cannot verify these behaviours.

## Website and services

Host the website on Linux. Keep personal data and authenticated responses outside the cache used for the app shell. Show the timestamp of any permitted offline data. Handle cleared browser storage by offering setup again. The exact offline startup and update strategy remains open.

The [optional server](../explanation/backend.md) runs separately. Plan [notifications](notifications.md) per platform, including Web Push independently of native iOS distribution.
