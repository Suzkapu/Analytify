# Tech stack

Every addition or change to the tech stack needs explicit developer approval.

## Application

- **Rust:** write application and server code, project tests and custom automation in Rust. Keep RSX, CSS, SVG, database migrations and workflow configuration declarative. Review external tooling separately for FOSS licensing and permissions.
- **Dioxus:** shared interface for web, desktop, and mobile. Platform integration and mobile behavior still need testing.
- **RSX and CSS:** write interface structure in Rust using RSX and use CSS for styling. The web build may generate or use HTML and other required web assets.
- **Charts:** use a Rust-compatible chart or drawing solution. The library is not chosen yet.
- **QR codes:** plan for device linking and invitations. The library remains open.

### Approved libraries

The maintainer approved this list on 27 December 2026. Every further library still needs its own approval, in the pull request that adds it at the latest.

| Library | Used for |
| --- | --- |
| `dioxus` | Interface, routing and web build |
| `serde`, `serde_json` | Reading Spotify answers, saved preferences, rankings, plays and exports |
| `gloo-net` | Requests from the browser |
| `wasm-bindgen`, `wasm-bindgen-futures`, `js-sys`, `web-sys` | Browser storage, sharing, random numbers and focus |
| `sha2`, `base64` | Proof for the Spotify sign-in without a secret (PKCE). `sha2` also detects damaged records in saved files and marks the sessions, links and keys of both servers |
| `axum` | Answering requests in both servers. Approved on 26 December 2026 |
| `qrcodegen` | QR code for invitations |
| `reqwest` | Requests from the apps and from the server that collects |
| `tokio` | Waiting for the browser to come back in the apps, and both servers |
| `chrono`, `sys-locale`, `getrandom`, `dirs` | Local time, language, random numbers and the settings folder in the apps. The servers use the first and `getrandom` |
| `webbrowser`, `arboard` | Opening the system browser and the clipboard on Linux |
| `jni`, `ndk-context` | Clipboard, share menu and back button on Android |

`MainActivity.kt` and `Widget.kt` are small Kotlin classes. Android can only start such classes, everything else is Rust. `Widget.kt` only draws the home screen widget and opens the links in it. What it shows at which size is decided in `crates/widget`.

The charts are drawn with RSX and CSS and need no library.

## Data and background work

- **Spotify API:** use a Rust HTTP client for Spotify data. Support OAuth login, token refresh, and secure token handling. The client and platform-specific flows are not chosen yet.
- **Sync and collecting:** `apps/server` keeps its data in a file of its own, without Supabase. Only the previous Analytify used Supabase for that.
- **Supabase Realtime:** use it if live updates are needed for social features or administration. The features that need it are not decided yet.
- **Tokio:** use it for background work and timers in the optional backend. `apps/server` needs no scheduler, it looks at its list of due times.

## Infrastructure and testing

- **Caddy:** serve the website over HTTPS and forward requests to the optional backend when it is enabled. Caddy is infrastructure, not Analytify application code.
- **systemd:** run the backend as a separate service on a systemd-based server.
- **GitHub Actions:** run tests and build public-project releases.
- **Testing:** use `cargo test`. `dioxus-test` was planned for some GUI tests. It is not published on crates.io, calls itself experimental and depends on a Dioxus 0.8 alpha (checked 22 December 2026). Review it again after a stable release or propose an alternative for approval. The browser automation and accessibility testing tools are not chosen yet.
- **Checks on every push:** `cargo-deny` for licences and security warnings, `cargo-mutants` for the strength of the tests, `llvm-tools` from Rust itself for the lines without a test, `typos` for spelling and `lychee` for links. They only run on GitHub and are not part of the app.
- **Dependabot:** proposes updates once a week.

Notification providers and libraries still need to be evaluated. Rankings and plays are kept without a database library, see [how data is kept](../explanation/architecture.md#how-data-is-kept). The servers keep them in the same way.
