# Tech stack

Every addition or change to the tech stack needs explicit developer approval.

## Application

- **Rust:** write application and server code, project tests and custom automation in Rust. Keep RSX, CSS, SVG, database migrations and workflow configuration declarative. Review external tooling separately for FOSS licensing and permissions.
- **Dioxus:** shared interface for web, desktop, and mobile. Platform integration and mobile behavior still need testing.
- **RSX and CSS:** write interface structure in Rust using RSX and use CSS for styling. The web build may generate or use HTML and other required web assets.
- **Charts:** use a Rust-compatible chart or drawing solution. The library is not chosen yet.
- **QR codes:** plan for device linking and invitations. The library remains open.

### Proposed for the web app

These need approval with the pull request that adds them.

| Library | Used for |
| --- | --- |
| `dioxus` | Interface, routing and web build |
| `serde`, `serde_json` | Reading Spotify answers and saved preferences |
| `gloo-net` | Requests from the browser |
| `wasm-bindgen`, `wasm-bindgen-futures`, `js-sys`, `web-sys` | Browser storage, sharing, random numbers and focus |
| `sha2`, `base64` | Proof for the Spotify sign-in without a secret (PKCE) |
| `qrcodegen` | QR code for invitations |

The charts are drawn with RSX and CSS and need no library.

## Data and background work

- **Spotify API:** use a Rust HTTP client for Spotify data. Support OAuth login, token refresh, and secure token handling. The client and platform-specific flows are not chosen yet.
- **Supabase:** optional service for authentication and syncing data between devices. Core local use must not require Supabase. The Rust integration approach is not chosen yet.
- **Supabase Realtime:** use it if live updates are needed for social features or administration. The features that need it are not decided yet.
- **Tokio:** use it for background work and timers in the optional backend. Use `tokio-cron-scheduler` if calendar-style schedules are needed.

## Infrastructure and testing

- **Caddy:** serve the website over HTTPS and forward requests to the optional backend when it is enabled. Caddy is infrastructure, not Analytify application code.
- **systemd:** run the backend as a separate service on a systemd-based server.
- **GitHub Actions:** run tests and build public-project releases.
- **Repository checks:** use cargo-deny for licences and advisories from the first build and cargo-mutants once meaningful tests exist. Use lychee for links and typos for spelling.
- **Testing:** use `cargo test`. `dioxus-test` was planned for some GUI tests. It is not published on crates.io, calls itself experimental and depends on a Dioxus 0.8 alpha (checked 22 December 2026). Review it again after a stable release or propose an alternative for approval. The browser automation and accessibility testing tools are not chosen yet.

Notification providers and libraries still need to be evaluated. Storage and the HTTP client for a server are still open. The web app uses the [proposed libraries](#proposed-for-the-web-app).
