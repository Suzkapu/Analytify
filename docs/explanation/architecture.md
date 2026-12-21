# Architecture

Plan for one Cargo workspace with two entry points. The client should work on its own. Run the server for work that needs to continue after the client closes or requires a trusted online service.

## Where does the code go?

| Planned workspace area | Responsibility |
| --- | --- |
| `apps/client` | Start the app, select platform adapters, restore the session and route between features. |
| `apps/server` | Authorise online requests, run scheduled work and expose administration separately from the website. |
| `crates/core` | Shared types and Rust traits for reading data, storing it and requesting system services. |
| `crates/ui` | Shared Dioxus components, theme roles, accessibility and common loading and error states. |
| `crates/spotify` | Spotify authorisation, scopes, pagination, rate limits and conversion to app types. |
| `crates/storage` | Local database, migrations, sync checkpoints and account separation. |
| `crates/platform` | Browser and operating system adapters for login callbacks, credentials, sharing and notifications. |
| `crates/features/` | Start with auth, stats and history. Add playlists, friends, sharing, compare, league and admin as they become relevant. |

Keep dependency versions and the lockfile at workspace level. Add a crate when it has a job. Keep the server and its privileged dependencies out of client builds.

## How a feature works

Keep the feature’s data types in its model, user actions in its service and the current selection and loading state in its screen state. Screens and feature-specific components render that state. Move a component into the shared UI when another feature needs the same behaviour.

For example, when someone switches from four weeks to six months in Stats:

1. The screen asks the Stats service for the selected account, ranking type and period.
2. The service reads any permitted local result and shows its date. The Spotify adapter requests fresh data directly from Spotify.
3. Discard a late response if the account or selection has changed. Only replace a saved ranking after the whole result arrives.
4. If the refresh fails, keep the previous permitted result, show when it was updated and offer retry.
5. If sync is enabled, queue eligible changes for the selected account. A sync failure leaves the local result usable.

Keep the core independent of Dioxus, platform APIs and provider-specific responses. Use the same traits with sample data in tests. A future source must identify which features it supports and keep its records separate from other sources.

## Which services do I need?

| Task | Where it runs |
| --- | --- |
| Connect Spotify, fetch current music data and read permitted local data | Client, without an Analytify account |
| Sync selected data between devices | Optional Analytify account and Supabase |
| Collect data while the app is closed | Optional [Rust backend](backend.md) with separate permission |
| Friends, private access, group comparisons, leagues and administration | Online service with server-side access checks |

Personal sync and background collection are independent choices. A friendship never grants access to personal history. The website and server may share a machine and must be deployable separately. See the [platform boundaries](../reference/platform-support.md) and [technology choices](../reference/tech-stack.md).
