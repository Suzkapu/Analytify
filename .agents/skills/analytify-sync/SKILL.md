---
name: analytify-sync
description: "Plan or verify Analytify storage, offline reconciliation, background collection, idempotency and migration recovery."
---

# Sync and recovery

Start with [the project plan](../../../docs/explanation/backend.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Start with a table of data owner, source, stable identity, permitted lifetime and destination. Treat a play, a ranking snapshot and a sync checkpoint as different records. If identity cannot be established, surface ambiguity and preserve the original.

1. Exercise local-only, sync-only, collection-only and both enabled. Turning on sync cannot recreate a day nobody collected. A server outage must leave permitted local views usable.
2. Stage complete rankings before replacing a good one. Commit a history batch and its checkpoint together where possible. Across services use repeatable operations and reconcile after interruption.
3. Distinguish duplicate delivery from repeated listening. Handle late arrivals, stale devices, deletion markers and rate limits. Recheck permission before retrying a job. Record partial coverage separately from zero plays.
4. For migrations, use an isolated restore first. Reconcile per owner, source, period, capture date, ordered ranks and individual play times. Stop on unknown ownership, missing records or duplicates. Preserve a recovery path.

Test vector: receive plays A at 09:00 and A at 09:04. Interrupt acknowledgement, replay the batch and restart. Expect two plays, one completed checkpoint and no second upload of a deleted record. Simulate an older device reconnecting after deletion.

Return the invariant, failure point, expected recovery, evidence and unresolved retention decisions. Never treat a successful backup as proof that restore works.

## Sources

Course basis (PDF page numbers where given) — TCD3 Unit Testing pp. 18–24 on observable state and boundary cases. Deployment & Monitoring pp. 7–10 on versioning and health. Database guidance below is supplementary.

[PostgreSQL · Transactions](https://www.postgresql.org/docs/current/tutorial-transactions.html) · [Google SRE · Monitoring](https://sre.google/sre-book/monitoring-distributed-systems/)
