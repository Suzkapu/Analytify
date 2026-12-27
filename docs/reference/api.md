# Client and service communication

The requests for sync and collecting exist, see [the server](../how-to/sync-server.md#requests). The rest is a plan. Planned contract for the [local-first architecture](../explanation/project-plan.md). Operation names describe behaviour. Routes, client libraries and storage engines remain open.

## Who calls whom?

- The client reads local state and contacts Spotify directly for permitted foreground work. It uses the system browser for sign-in. No optional server is required to reconnect with a valid saved client ID.
- When a user chooses an online task, the client authenticates the optional account where required. The Rust service verifies the session, derives the actor and checks the requested resource on each operation. Use Supabase for the planned account and sync boundary. Route privileged writes through the service. Enforce equivalent access policies on any directly accessible data. Never ship service credentials.
- A worker runs a separately authorised job for one owner and source. It must recheck the grant before publishing results. The client can retrieve those results without enabling uploads of unrelated records.
- Use authenticated HTTPS requests for service data. A live event or push, if enabled, only prompts a fresh authorised read. Reconnect from a cursor after missed events. The ordinary refresh path works without a live subscription.

## Operations

| Request | Required scope and inputs | Successful response and retry rule |
| --- | --- | --- |
| Start, inspect, approve, redeem or cancel pairing | Separate authenticated issuing device and bound requesting device. See [pairing](startup.md#link-another-device). | Show the pending device and expiry. Approve once. A replay grants nothing. |
| Read sync changes | Account, source, allowed categories, cursor and page limit | Ordered changes, deletion markers and continuation cursor. Persist the cursor with the applied page. |
| Submit changes | Same scope, base revision, operation IDs and bounded batch | Per-operation outcome and new revision. Repeat delivery returns the recorded outcome. Reconcile stale bases first. |
| Set collection policy | Verified owner, source grant, categories, schedule and expected revision | Effective interval, next run and job state. Stopping invalidates pending writes. |
| Invite or decide | Purpose, intended recipient or unclaimed invitation, expiry and expected state | One terminal decision per invitation. Link claims that need owner review grant no early access. |
| Read or revoke a share | Specific grant, resource, action and current relationship | Return only permitted data. End access immediately on withdrawal. Remove obsolete local views on notification or revalidation. |
| Update a comparison | Room, revision, participant and private selection or confirmation | Return participant states only until all confirm. Exclude private selections and source metadata from other members’ responses. Bind the result to the confirmed revision. A changed input invalidates all confirmations and the prior result. |
| Submit a league pick | Member, league, round and eligible track | Return one decision per member and round across devices. The service owns the clock and scoring evidence. |
| Retry a job | Authenticated administrator, job ID, expected state and reason | Return existing attempt or create one eligible retry. Log actor, time, operation and outcome without private content. |

The service must validate identifiers, ownership, purpose, scope, revision and expiry independent of the UI. Recheck access after waiting for external work. A retry key is scoped to the actor and operation. Reject reuse with different content. Never let a cached reply return data after a grant ends.

## What the screen does on failure

| Outcome | Response |
| --- | --- |
| Offline or temporarily unavailable | Keep eligible local content with its timestamp. Retry bounded reads with backoff. Preserve the draft. |
| Expired session | Refresh once if permitted. Otherwise reconnect the affected account and recheck the destination. |
| Denied, blocked or expired | Stop retries, clear restricted content and explain the next safe action without exposing private details. |
| Rate limit | Respect the provider or service delay. Combine duplicate requests. Show the next possible retry. |
| Provider quota used up | Spotify answers with status 429 and the reason `QUOTA_EXCEEDED`. Stop automatic retries. Keep saved content and explain that refresh is unavailable for now. |
| Stale revision | Fetch current state. Preserve the local draft. Require a fresh choice if recipients, visibility or contents changed. |
| Unknown write result | Query the operation status before repeating. For a provider write with no reliable reconciliation, ask before creating another copy. |
| Unsupported client or data version | Preserve data, stop incompatible writes and show the update path. Test previous supported clients before deployment. |

Use an opaque request reference for support. Keep secrets, PINs, pairing links, raw callback queries, tokens and personal listening details out of diagnostics. Test cancellation, timeout after commit, duplicate delivery, out-of-order results, revocation during a request and old clients after migration.
