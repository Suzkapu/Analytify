# Backend requirements

The first online milestone is [0.1.0](../../ROADMAP.md). Someone using only the local app should still be able to refresh Stats directly from Spotify when the Analytify server is down.

## Sync between devices

- Show which account is connected, which categories are selected and what the first upload includes. Keep sync off until the user chooses it.
- Reconcile local and remote data on first connection. Keep records separate by verified account and source. Merge repeated deliveries of the same play without merging different plays of the same song.
- Preserve the ranking type, period, capture time and order of each saved ranking. Advance the sync checkpoint only after a complete batch is saved.
- Record deletions so an older device cannot bring deleted entries back. Show pending changes, the last success and a retry action after an interruption.
- Pausing sync stops transfers. Keep deleting online data and signing out as separate actions.

## Automatic collection

1. Ask separately for permission to refresh Stats or History while the app is closed. Explain which data and credentials the server needs and how long it may keep them.
2. Offer a daily ranking refresh and a separate history interval. Apply service limits and show the actual next run. Adjust the history interval to the source’s available history and request budget.
3. Persist due times and checkpoints. Before starting a job, check current consent, account, permissions and whether another worker is already running it.
4. Fetch complete rankings and collect available plays since the last checkpoint. Keep the last good result on failure. Mark gaps when a source cannot return all missed plays.
5. Make eligible results available to the requesting account on its next connection. With personal sync off, retrieve only the requested background results and leave unrelated local history on the device.
6. Retry temporary failures with bounded delays, honour rate limits and resume interrupted work without duplicates. Stop on revoked credentials and show **Reconnect Spotify**. Spotify access also ends [six months after the user authorised it](https://developer.spotify.com/documentation/web-api/tutorials/refreshing-tokens). Refreshing does not extend it. Warn before that date and mark the gap if nobody reconnects.
7. Stop when Spotify reports an [exhausted quota](../reference/api.md#what-the-screen-does-on-failure). Retrying cannot help until the quota is available again.
8. When disabled, cancel pending runs and remove credentials no longer needed by another authorised task.

Plan to use Tokio for timers and background work. Consider the calendar scheduler listed in the [tech stack](../reference/tech-stack.md) only if needed. The storage engine for job state, exact interval limits and retention periods remain open.

## Access and recovery

Check the account and its current access on every private operation, including administration. Keep privileged credentials and job state out of the public client API. Record operational failures without logging tokens or listening data.

Follow the [recovery plan](../how-to/backup-and-recovery.md) for existing stats, history and the required account mapping. Other data from the previous app stays there. Do not modify the existing database without separate approval.
