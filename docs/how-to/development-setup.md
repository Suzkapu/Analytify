# Run the web app on your computer

## Start it

1. Install [Rust](https://rustup.rs). The repository selects the version and the web target.
2. Install the Dioxus command line tool with `cargo install dioxus-cli --version 0.7.12 --locked`.
3. Run `dx serve --web --package analytify-client` and open the address it prints.
4. Choose the sample on the login screen to look around without an account.

For Spotify, use the client ID of your own Spotify app. Register the address shown in the setup guide as its redirect URI. Spotify accepts `http://127.0.0.1` with a port for local use, `localhost` is refused. The client ID stays in this browser. There is no client secret.

Never commit real listening data. Tests and the sample use invented artists and songs.

## Check a change

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --target wasm32-unknown-unknown --features analytify-client/web -- -D warnings
cargo test --workspace
dx build --web --release --package analytify-client
```

GitHub runs the same commands on every push. The finished site is in `target/dx/analytify-client/release/web/public`. The web server must answer unknown paths with `index.html`, otherwise a link such as `/playlists` fails on reload.

## Where to change something

| I want to change | Look in |
| --- | --- |
| Addresses, navigation, sign-in, which source is active | `apps/client` |
| Types for songs, plays and playlists, dates, preferences, the `Source` trait | `crates/core` |
| Buttons, dialogs, colours, wordmark, languages | `crates/ui` |
| Browser storage, sharing, redirects | `crates/platform` |
| Requests to Spotify and its sign-in | `crates/spotify` |
| Invented data for the sample | `crates/sample` |
| One page and its rules | `crates/features/<name>` |

A feature keeps its rules in plain functions with tests next to them. Screens call those functions. Features receive data through the `Source` trait and don't know whether it comes from Spotify or the sample. A new source states what it supports, and the client hides pages it can't fill.

## What needs a server

The sample keeps friends, sharing, group comparisons, Song League and administration in memory. They reset on reload. With Spotify, the app offers Stats, History and Playlists. Sync, background collection, push notifications, pairing and invitations to real people need `apps/server`, which does not exist yet.

## Put it online

A push to `main` runs all checks and then publishes the finished site on [analytify.dynv6.net](https://analytify.dynv6.net). Only a merged release pull request should get there. `deploy/web.sh` copies the build next to the current version, switches over and checks the live page. If the check fails, it switches back.

Older versions stay on the server. To return to one, revert the release on `main`, or point the web folder back to the earlier folder in `analytify-releases`.

The server only runs code from its own address. `deploy/allow-wasm.sh` adds the permission for WebAssembly to that rule once. Text can't be run as code, so the app must not use `document::eval` or `document::Title`. Use `TabTitle` for the tab name.

`apps/client/public/ngsw-worker.js` removes the offline worker of the previous app from returning browsers. It has to be JavaScript at this address.
