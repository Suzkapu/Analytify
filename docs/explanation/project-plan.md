# How Analytify fits together

Analytify is in planning. A listener should be able to connect Spotify, read a ranking and come back tomorrow without creating a second account. A second device, unattended collection or a shared room adds a reason to use the optional service. Explain that reason at the action that needs it.

## Where to review each decision

| Review question | Source of behaviour | Evidence to collect |
| --- | --- | --- |
| What happens on launch, reconnect and account change? | [Startup](../reference/startup.md) and [agreement](../reference/privacy.md#do-we-need-an-agreement-control) | [Handoff and cancellation](../how-to/interaction-checks.md#transitions-that-are-easy-to-miss) |
| What changes between a phone and a wide window? | [Screen map](../reference/screens.md), [shared design](design.md) and [feature extension](architecture.md#add-a-feature-without-duplicating-platforms) | [Layout boundaries](../how-to/interaction-checks.md#find-layout-failures-between-reference-sizes) and [glass](../how-to/interaction-checks.md#glass-and-palette-review) |
| How do rankings, playlists, requests and leagues work? | [Feature flows](../reference/features.md), [pending actions](../reference/notifications.md#pending-actions) and [league rules](../reference/song-league.md) | [Walkthroughs](../how-to/interaction-checks.md#feature-walkthroughs) and [workflow combinations](../how-to/test.md#replay-every-workflow) |
| Which data can cross a device boundary? | [Service contracts](../reference/api.md) and [privacy](../reference/privacy.md) | [Sync, interruption and access checks](../how-to/interaction-checks.md#across-devices-and-failures) |
| How does an issue reach a package? | [Contribution rules](../../CONTRIBUTING.md), [updates](../how-to/dependency-review.md) and [parallel checks](../how-to/build.md) | [Mutation tests](../how-to/test.md#mutation-testing), [compatibility and packages](../how-to/build.md#additional-required-checks) |
| How can an operator test and release safely? | [GitHub controls](../how-to/github-actions.md) and [one-way test data](../how-to/server-operations.md) | [Verified restores](../how-to/backup-and-recovery.md) and [release rehearsal](../how-to/release.md) |

## Follow one song through the app

1. Open Login. Try a theme or connect using the [one-time setup](../reference/startup.md#how-do-i-sign-in). After a verified return open Songs, four weeks, latest available result. Nothing is selected.
2. Select Uferlicht. The ranking keeps its position while details open. Select the same title again to dismiss. The cover always opens the linked Spotify item. Use the same behaviour when the track appears in a playlist or recommendation.
3. On the next visit, open an earlier permitted snapshot. Compare two actual dates. History answers when the track played. A rank cannot answer how often.
4. To keep the result on another device, connect the optional account, review the first upload and enable sync for rankings. History stays on this device. To obtain tomorrow's ranking with both devices closed, enable collection separately.
5. To share, name the recipient and show the exact scope. A friendship, a comparison and a league membership each have their own permissions. Closing a room ends access through that room.

All source-dependent examples assume permitted data. Use synthetic fixtures until the [provider checks](decisions/README.md#which-data-can-we-use) are resolved. Public use from the first patch is a release goal. A successful developer login alone cannot close that check.

## One product, two entry points

```mermaid
flowchart TB
    UI[Shared Dioxus shell and feature screens] --> Use[Feature actions and state]
    Use --> Local[Account-scoped local store]
    Use --> OS[Platform services and credential store]
    Use --> Direct[Spotify adapter]
    Direct --> Provider[Spotify]
    Use --> Remote[Optional online adapter]
    Remote --> Auth[Optional account authentication]
    Remote --> API[Rust service]
    Auth --> SB[Supabase]
    API --> SB
    API --> Jobs[Scheduled jobs and checkpoints]
    Jobs -->|Separate authorisation| Provider
    Jobs -->|Permitted results| API
```

Arrows show who calls whom. The PWA host delivers the app shell. Caddy can route the website and API independently. Opening the app does not register a device, contact an optional account service or start a collection job. Document unavoidable website requests separately. Serve no authenticated result from a shared shell cache.

Start with a single modular Rust service. Keep the scheduler and handlers in separate modules of that service. Split deployment only when measured workloads require it. Use [the existing stack](../reference/tech-stack.md). This plan selects no new database, protocol library, queue, chart package or identity provider.

### Proposed workspace

Use [the workspace map](architecture.md#where-does-the-code-go) as the ownership list. Create a module when the first working flow needs it.

| Boundary | Owns | Must stay outside |
| --- | --- | --- |
| Client entry point | Startup, route history, active account, platform wiring, session lifetime | Ranking rules, admin credentials |
| Shared UI | Shell, toolbar, back and close, theme roles, adaptive collections, details, calendar, focus and status announcements | Provider requests and authorisation |
| Feature modules | Domain rules, actions, view state and feature-specific views | Global layout forks, raw provider payloads |
| Shared core | Stable IDs, source capabilities, result types, narrow interfaces for storage, clock and remote work | Dioxus, platform APIs and server runtime |
| Client adapters | Local migrations, provider calls, optional service transport and system services | Cross-account policy decisions |
| Server entry point | Authenticated operations, resource grants, reconciliation, jobs, administration and recovery | Trust in client-provided roles or account names |

For each feature keep model, actions, screen state, views and test fixtures together. For example, Stats owns rank arithmetic. A playlist may reuse a ranking view without importing the Stats screen. The shared date picker returns dates. The feature decides whether those are snapshots, play windows or playlist addition dates.

Compose small views from the same primitives. Put navigation, active layout preferences and theme in the shell. Let a feature own the query, current item, active filters and return anchor. Keep server state behind a feature action. Share request and response shapes when useful, keeping database records and internal permissions private. See [client and service operations](../reference/api.md).

## Which data moves?

Sync and collection give four combinations. A shared task can run independently in any of them.

| Choice | On this device | At the optional service | When offline or stopped |
| --- | --- | --- | --- |
| Local only | Direct provider login and refresh. Save only permitted results. | No personal sync or scheduled work. | Open eligible saved results with age and gaps. Fresh calls need the provider. |
| Sync only | Preview categories, commit eligible changes locally and queue delivery. | Reconcile the selected categories across authorised devices. | Keep pending work visible. Recheck access on resume. |
| Collection only | Request the results collected for this account. | Run only the authorised jobs within source limits. | A missed collection window stays a gap. Do not upload existing device history. |
| Both | Merge manual refreshes, other devices and collected results. | Keep one identity for each real event across delivery paths. | Resume each checkpoint independently. Turning one function off leaves the other unchanged. |
| Shared task | Show the scope, participants and confirmation. | Verify each grant and current room revision before disclosure. | Keep private drafts local. Revalidate before revealing a result or changing access. |

The optional account can exist with both switches off. Linking a device does not turn either switch on. A provider outage, an unavailable Analytify service and a device with no network have different recovery paths. Continue direct provider work during an Analytify outage. If the identity of the current local user cannot be established, keep personal content locked. Explain how to reconnect. Never display the last user's list as a placeholder.

### Data ownership

| Record | Identity and authority | Lifetime and destination |
| --- | --- | --- |
| Display preferences | Device defaults, per-area overrides and navigation by form factor | Local until reset. Keep them out of listening-data sync. Separate account-specific destinations on account changes. |
| Provider connection | Platform registration, verified provider subject and installation. For Spotify use [`account_id`](https://developer.spotify.com/documentation/web-api/reference/get-current-users-profile) as the subject. | Keep the public client ID apart from protected session credentials. Remove credentials at disconnect. Never copy a token through device pairing. |
| Ranking | Owner, source, kind, period and capture identity. Keep ordered entries, captured instant, time zone and completeness. | Stage partial results out of sight. Keep each complete permitted snapshot subject to source expiry and deletion. |
| Play | Owner, source and stable event ID when available. Preserve occurrence time and precision. | Distinct listens survive retries. Keep ambiguous events distinguishable until reconciled. Record missing windows separately. |
| Playlist | Source, owner, playlist ID, revision and ordered occurrences | Keep duplicate positions in the original. Deduplicate only the comparison set. Expire invalid or revoked cached material. |
| Sync work | Verified owner, device, operation ID and last applied change cursor | Persist until acknowledged or cancelled. Exclude credentials from the queue. Retain deletion markers until stale writers cannot revive data. |
| Invitations, grants and rooms | Server-issued IDs, owner, recipient, scope, revision and expiry | Enforce expiry, block, withdrawal and room closure at read and write time. Do not infer access from friendship. |
| Collection | Account, source, purpose, scheduled window and grant revision | Retain only required job state and separately authorised credentials. Cancel future work on withdrawal. |
| League | Membership, league time zone, round and pick. Record the source of each credited result. | Keep the favourite private to the member. Preserve scores according to the [league rules](../reference/song-league.md) and permitted retention. |

Before saving any real category, specify legal basis, permitted duration, deletion, backup expiry and offline behaviour. If persistence permission is unresolved, keep that path disabled. A retention table without actual approved durations is insufficient for release. The [data model](../reference/data-model.md) lists the saved fields.

## From a click to a saved result

1. Resolve the verified account, source, period, selection and a new request generation. Read an eligible local result immediately. Show the capture date and an unobtrusive refresh state.
2. Fetch only the missing work. Combine equivalent in-flight reads. Bound parallel requests per source and respect provider retry guidance. Avoid holding a database transaction while waiting for the network.
3. Validate owner, source, grants and generation again. Discard late completions after account switch, period change or revocation. Cancel abandoned work where possible.
4. Publish a complete snapshot atomically. Save a play batch and its checkpoint together. When sync is enabled, include the eligible outgoing operation in that same local commit. Keep the last good data if the write fails.
5. The sync worker sends a bounded batch with operation IDs. A repeated delivery returns the existing result. Persist received records and the next cursor together. A lost response can be replayed. A stale device beyond deletion retention must reconcile again before uploading.
6. Restore focus, selection and scroll by item identity. Keep a previously selected song's history available if it left a complete ranking. Distinguish that case from an incomplete result or a failed request.

Handle concurrent changes by domain. Keep independent snapshots, use the service's current grant revision for access and ask for review when two edits compete for the same shared object. A disconnected device cannot win a conflict by reporting a later clock time. Treat saving a private playlist as a separate user action. Reconcile an uncertain provider write before retrying to avoid duplicate playlists.

## Delivery sequence

Follow the [roadmap](../../ROADMAP.md) for steps and milestones. Each patch should finish a user task across the layers it needs.

| Phase | Deliver in order | Evidence before moving on |
| --- | --- | --- |
| Before step 1 | Build the [walking skeleton](../../ROADMAP.md#walking-skeleton). Check permitted Spotify use, an independent source, agreement, shell and shared test fixtures. | Successful and cancelled returns on Windows, Linux, web and Android, no optional traffic on first visit, documented provider decision. |
| Steps 1–3 | Login, current Songs, Artists, accessible detail selection, period and search, then recent plays. | No preselected song. Retry and switching accounts preserve isolation. Direct refresh works with the optional service off. |
| Steps 4–5 | Account-scoped local migrations, complete snapshots, export and import, history gaps, one calendar and optional comparison. | Reopen after interruption. Import an exported file without duplicates. Compare two known snapshots. |
| Step 6 to 0.1.0 | Optional account, first upload, device linking, independent collection, revocation, upgrade and restore. | All four combinations above pass. Database, sync and collection are milestone requirements even though users may decline them. |
| Up to 0.2.0 | Playlist tabs, large-list loading, sorting, analysis, filtering and private copies. | Preserve selection across tabs and recover interrupted writes. |
| Up to 0.3.0 | Friends, share sheet, invites, blocking, reporting and notification preferences. | Pending requests remain actionable with push off. Friendship exposes no music. |
| Up to 0.5.0 | Private grants and revocation by 0.4.0. Then solo comparison, manual selection and group rooms by 0.5.0. | No stale access. Reconfirm after changes. Retry a single failed copy. |
| Up to 0.6.0 | League selector, picks, recommendations, scoring evidence and membership changes. | Verify authorised source, Friday rollover, replay safety and favourite fallback. |
| Up to 1.0.0 | Complete admin tools, optimise measured slow paths, rehearse upgrades and release. | Ship minimum controls alongside earlier services. Verify all supported platforms, recovery, accessibility and provider obligations before stable release. |

### How to work on a change

Write the failing behaviour test first. Make the smallest change that passes, refactor with the test green and add the next case. Keep deterministic clocks, source fixtures and independent accounts. Start with one local path and repeat through the real adapters where available. Never call live services as a prerequisite for a local unit test.

Use [parallel builds](../how-to/build.md), [manual controls](../how-to/github-actions.md) and the [release checklist](../how-to/release.md). Every push starts all unit tests. Run independent lint, docs, integration and target jobs concurrently when applicable. Start each system shard as soon as its own package exists. Missing required results block promotion. Test the exact artifact in staging before a separate production decision. Backup, isolated restore, deploy and rollback each need their own manual path. Keep application permissions independent of repository access.

## Decisions still needed

- Resolve the public provider tier, personal client ID model, exact registered callbacks and permitted historical uses before promising public access. Choose the [source for rankings and history](decisions/README.md#which-data-can-we-use) and settle league scoring separately.
- Confirm how people sign in to the optional account. Check the capacity, availability and off-site backup of the existing server before step 6.
- Confirm the published operator details, agreement wording, privacy notices, account evidence, retention and deletion windows before release.
- Choose server storage and integration libraries only after the platform checks and explicit stack decision. Validate the pairing threat model and service limits before enabling the shortcut.
- Validate the proposed layout widths, comparison fallback and genre weighting in the [interaction review](../how-to/interaction-checks.md). Treat the menu pictures as design references. Ship real controls and accessible text.
