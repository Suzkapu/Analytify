# Testing requirements

These requirements are still being worked on.

- Use test-driven development: write tests before production code.
- Tests should cover everything.
- Use `cargo test` and use `dioxus-test` for some GUI tests.

- Use GitHub Actions to run tests and build public-project releases, including Apple builds on macOS runners. Apple signing and distribution still need setup.
- Choose a browser automation tool for Chrome, Firefox, and Safari-related coverage.
- Test keyboard, screen reader, and touch accessibility. The testing tools are not chosen yet.
- Test notification permission denial and revocation, token rotation, duplicate delivery, offline devices, notification clicks, and multiple devices.
- Plan and test Android and iOS packages, Windows and macOS builds, and Linux AppImage and Flatpak builds for the required architectures.

## Test layers

- **Unit tests:** very fast; run on every build.
- **Integration tests:** run on every push.
- **System tests:** run on pull requests when trying to merge into main.

## Feature walkthroughs

These are planned checks. Use sample accounts and music.

| Who is trying to do what? | Try it | What should happen? |
| --- | --- | --- |
| First visit on a phone | Skip the theme preview, cancel Spotify login and try again. | Reach Stats without registering for sync. One saved ranking has no movement indicators. |
| Returning listener | Follow the [two dates example](../tutorials/getting-started.md), change theme and go back. | Keep the search, rank, dates, scroll position and focus. A missing comparison never makes every song new. |
| Someone looking for a song | Play it twice, refresh History and search by artist in lower case. | Find both plays once each. Keep an offline gap visible. |
| Collector with a large library | Open a playlist with over 5,000 songs. Switch tabs while loading. Disable features on an expanded artist. | Keep progress and update both the count and songs. No cut-off at 5,000. |
| Two people comparing favourites | Switch from common songs to all songs after one person confirms. Interrupt one Spotify copy. | Require fresh consent before showing additional songs. Retry only the failed copy. |
| Recipient of a private playlist | Save a copy, revoke access as the owner and reopen the invitation. | The link no longer works. Updates stop and the Spotify copy remains. |
| League member | Submit on Thursday and again on Friday across a clock change. Replay the same daily result. | Use league-local dates. Score each pick from the following day. Count each result once. |
| Someone switching accounts | Start a refresh, sign out, then open a different account. | No old results or notifications appear in the new account. |
| Administrator | Retry a failed job after the owner stopped sharing. Try the same action as a regular user. | The job stays stopped. The regular user has no administrative access. |
