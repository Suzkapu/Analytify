# Server operations

The [website](development-setup.md#put-it-online) runs as static files. The [server for sync and collecting](sync-server.md) is installed by its own workflow. The rest of this page is a plan. The staging and switch procedures apply from the first hosted service, planned for roadmap step 6. Use the maintainer's existing server and keep encrypted backups in a second location.

- Use Caddy on a Linux server to serve the website/PWA over HTTPS and forward API requests to the optional Rust backend when it is enabled.
- Run the backend independently as a separate systemd service on a systemd-based server. The website and backend may share a machine but must be deployable and operable separately.
- Configure a domain, HTTPS, PWA caching and offline behavior, deployment, rollback, and monitoring when implementing hosting.
- Add logs, health checks, and a way to see failures in scheduled tasks. Monitoring tools are not chosen yet.
- Measure performance with the actual application and server. No performance target or benchmark has been established yet.

## Test the current release and the candidate

Use three separate roles. Development runs synthetic fixtures. Staging runs the current production artifact or the candidate against a disposable test database. Production owns real traffic and jobs. Both production slots below belong to production. Staging never becomes a live slot.

1. In GitHub choose **Refresh test data**. A trusted production-side export job reads a consistent snapshot of specifically permitted records. Start with synthetic equivalents until the data purpose, provider terms, privacy review and retention permit export. Never send a raw backup to staging. Omit private identifiers, tokens, sessions, invitations, free text, real delivery addresses and identifying combinations of listening data. Pseudonyms alone cannot establish anonymity.
2. Build an allowlisted, minimised fixture inside the trusted boundary. Preserve useful relationships with fresh test IDs and synthetic values. Reject unexpected columns and failed disclosure checks. Publish an integrity-checked, expiring snapshot with schema revision and capture time through a one-way handoff. Give staging read access only to that output. No production credentials, network route back or shared writes. Keep sensitive content out of Actions logs and artifacts.
3. Refresh automatically after a verified scheduled snapshot and before candidate tests, plus on demand. Show the data timestamp, freshness limit and last successful refresh. Load a fresh test database, check counts, isolation and deletions, then replace the old test copy. Expire old copies and invalidate affected fixtures on withdrawal. On failure mark stale, block freshness-dependent checks and use synthetic cases. Never fetch the same music again for staging.
4. Choose **Test release** with Current production or Candidate and a fixture reference. Use the same immutable package digest with test-only endpoints and credentials. Compare both builds on independent clones of that fixture. Disable live OAuth, provider writes, delivery, invitations, collection and production callbacks. Use test doubles for external effects. Verify attempted connections to live services are denied. Discard local edits at reset.
5. Promote only verified artifacts from the trusted build store. No test databases, queues, credentials or runtime configuration flow back. Test this by changing a synthetic record, refreshing again and checking that it never reaches production.

Keep the [restore rehearsal](backup-and-recovery.md) in a separate restricted recovery environment. Review isolation against the [OWASP database guidance](https://cheatsheetseries.owasp.org/cheatsheets/Database_Security_Cheat_Sheet.html) and [project privacy requirements](../reference/privacy.md).

## Switch live traffic without a planned outage

Use blue/green deployment with the planned Caddy and systemd services. The target is continuous availability. Prove it under load before claiming it.

1. Check spare capacity, current error rate, latency, sync lag, active connections and last successful job. Define stop thresholds and observation duration before starting. Lock the production change. Complete a fresh backup and isolated restore check for every production deployment and before separate migrations.
2. Expand the production schema with backwards-compatible changes first. Rehearse on an isolated copy. Bound lock waits and backfill in resumable batches. If the change cannot run safely online, halt and plan a maintenance window.
3. Keep blue serving. Start green on a separate local endpoint with the tested digest and production configuration. Disable duplicate schedulers. Check readiness, schema compatibility and read-only smoke requests. Keep old PWA assets available to cached clients.
4. Validate the new route, then use [Caddy reload](https://caddyserver.com/docs/command-line#caddy-reload) to direct new requests to green. Drain old connections with bounded timeouts. Test reconnect and replay for long-lived sessions. Transfer exclusive job ownership with a checked lease and idempotent job IDs. Never replay a real write to both slots.
5. Monitor the agreed window and test login, refresh, writes and background progress. On unsafe behaviour route back to blue, restore job ownership and reconcile writes. Stop incompatible writes if rollback cannot safely read the data. A routing rollback leaves the database intact. Restore a database only through an explicit incident decision.
6. Retire blue after the rollback window. Remove old fields in a later release once older writers and offline queues have a safe upgrade path. A single host still needs a separate hardware failure plan.
