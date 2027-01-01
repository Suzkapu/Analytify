# Run Analytify on your computer

## Start it

1. Install [Rust](https://rustup.rs). The repository selects the version and the web target.
2. Install the Dioxus command line tool with `cargo install dioxus-cli --version 0.7.12 --locked`.
3. Run `dx serve --web --package analytify-client` and open the address it prints.
4. Choose the sample on the login screen to look around without an account.

The Song League without Spotify is a second app. Start it with `dx serve --web --package analytify-song-league`.

The website and the apps for Linux, Windows and Android are the same project. For the Linux or Windows app, install the [system requirements of Dioxus](https://dioxuslabs.com/learn/0.7/getting_started/) and run `dx serve --desktop --package analytify-client`. For Android, install the SDK and NDK through Android Studio and run `dx serve --android --package analytify-client`.

For Spotify, use the client ID of your own Spotify app. Register the address shown in the setup guide as its redirect URI. Each version of the app has its own:

| App | Redirect URI |
| --- | --- |
| Website | `https://analytify.dynv6.net/callback` |
| Linux and Windows | `http://127.0.0.1:43821/callback` |
| Android | `net.dynv6.analytify://callback` |
| `dx serve --web` | The printed address with `127.0.0.1` and `/callback`. Spotify refuses `localhost`. |
 The client ID stays in this browser. There is no client secret.

Never commit real listening data. Tests and the sample use invented artists and songs.

## Check a change

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --exclude analytify-server --exclude analytify-song-league-server --target wasm32-unknown-unknown --features analytify-client/web -- -D warnings
cargo clippy --package analytify-song-league --target wasm32-unknown-unknown --features web -- -D warnings
cargo test --workspace
dx build --web --release --package analytify-client
dx build --web --package analytify-song-league
dx build --web --package analytify-storage --example browser
cargo build --package analytify-server
cargo test --package analytify-client --test browser -- --ignored
```

GitHub runs the same commands on every push. The finished site is in `target/dx/analytify-client/release/web/public`. The web server must answer unknown paths with `index.html`, otherwise a link such as `/playlists` fails on reload.

After a change to the libraries, run `cargo run --package analytify-notices`. It writes the list of libraries and licences that is part of every app. A test fails while the list is out of date.

## Where to change something

| I want to change | Look in |
| --- | --- |
| Addresses, navigation, sign-in, which source is active | `apps/client` |
| Types for songs, plays and playlists, dates, preferences, the `MusicSource` trait | `crates/core` |
| Buttons, dialogs, colours, wordmark, languages | `crates/ui` |
| Storage, sharing, clipboard, way back from the browser, separate for web, desktop and Android | `crates/platform` |
| Window, back button, app icon and Android manifest | `apps/client/src/native.rs`, `apps/client/icons`, `apps/client/android` |
| Home screen widget: sizes and contents, filling it, drawing it on Android | `crates/features/widget`, `apps/client/src/widget.rs`, `apps/client/android/widget` |
| Requests to Spotify and its sign-in | `crates/spotify` |
| Plays from a scrobbler | `crates/scrobbler` |
| Members, invitation links and sessions of the Song League, rules for friends | `crates/members` |
| Sync and collecting | `crates/sync` and `apps/server`, see [how to run it](sync-server.md) |
| Requests to the Song League | `apps/song-league-server`, see [how to run it](song-league-server.md) |
| Invented data for the sample | `crates/sample` |
| One page and its rules | `crates/features/<name>` |

A feature keeps its rules in plain functions with tests next to them. Screens call those functions. Features receive data through the `MusicSource` trait and don't know whether it comes from Spotify or the sample. A new source states what it supports, and the client hides pages it can't fill.

## What needs a server

The sample keeps friends, sharing, group comparisons, Song League and administration in memory. They reset on reload. With Spotify, the app offers Stats, History and Playlists, and saves a playlist as a private copy. Sync, background collection, push notifications, pairing and invitations to real people need a server. For sync and collecting there is [one](sync-server.md). The website finds it at its own address, and the switches are in the settings.

## Publish the apps

GitHub builds an AppImage and a Debian package for x86-64 and ARM64 each, a Windows installer and an ARM64 Android app on every push with code changes. It starts the AppImages without the WebKitGTK of that computer, installs and uses the Windows app, and clicks through the Android app in an emulator. On `main` it then publishes them as a prerelease.

The Android app needs the repository secret `ANDROID_SIGNING_KEY`, a private key followed by its certificate as PEM text. Without it, the release comes without the Android app. Keep a copy outside GitHub, because Android refuses updates signed with another key. For Obtainium, add `https://github.com/Suzkapu/Analytify` and include prereleases.

On Android the Spotify sign-in stays in the app's private folder until you sign out. On Linux and Windows it ends with the app.

The Windows installer is not signed, because that needs a paid certificate. Windows therefore warns about an unknown publisher. **More info** and then **Run anyway** starts it. The app installs for the current user and needs no administrator. It expects WebView2, which Windows 11 always has. On Windows 10 it can be missing and comes from [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).

## Put it online

A push to `main` runs all checks and then publishes the finished site on [analytify.dynv6.net](https://analytify.dynv6.net). Only a merged release pull request should get there. `deploy/web.sh` copies the build next to the current version, switches over and checks the live page. A second job opens every page in Chrome. If a check fails, the previous version comes back.

To look through a published website from here, name it: `WEBSITE=https://analytify.dynv6.net cargo test --package analytify-client --test browser -- --ignored every_page_opens`.

Older versions stay on the server. To return to one, revert the release on `main`, or point the web folder back to the earlier folder in `analytify-releases`.

The server only runs code from its own address. `deploy/allow-wasm.sh` adds the permission for WebAssembly to that rule once. Text can't be run as code, so the app must not use `document::eval` or `document::Title`. Use `TabTitle` for the tab name.

`apps/client/public/ngsw-worker.js` removes the offline worker of the previous app from returning browsers. It has to be JavaScript at this address.

`apps/client/public/offline-worker.js` keeps the website’s own files, so that it opens without a connection. It finds them through `index.html`, so a new file under `assets/` needs no list. Such a file is never loaded twice, so `apps/client/public/assets/start-….js` needs a new name after a change. A test names it. It never saves answers from Spotify.
