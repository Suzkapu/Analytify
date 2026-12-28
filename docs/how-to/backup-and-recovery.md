# Backup and recovery

- Define backup, recovery, and restore testing for the new service.
- Preserve all saved stats and listening history during migration. Carry over only these and the required account mapping, as far as the provider rules allow. People set up friends, shares and settings again.
- Test restoring a backup before switching over. Compare rankings by account, period, date, item and rank. Compare plays by account, time and track, including repeated plays and gaps.
- Stop the migration if records are missing, duplicated or assigned to the wrong account. Keep the original data recoverable.

The [data model](../reference/data-model.md#import-from-the-previous-app) says which records are imported and how. The backup and recovery process is not finished yet. Today each server makes a [daily copy](sync-server.md#backups) on the same computer and reads all of it before it replaces an older one. A second place, encryption and a restore that runs on its own are missing.

## Automatic and manual backups

Plan a scheduled backup of each configured service database and a matching [Database backup button](github-actions.md). Start with a daily schedule and a fresh backup before every production deployment and each standalone schema or data migration. Confirm the maximum acceptable data loss, restore time and retention period before enabling production. Exclude local-only device data.

- Take a consistent snapshot, encrypt it and store it outside the source database with restricted access. Keep keys separate. Do not upload database dumps to public Actions artifacts or print personal data in logs.
- Record an opaque backup reference, time, source environment, schema version, checksum and outcome. Alert on failures and overdue snapshots. Keep the last known good backup within the retention policy.
- Schedule isolated restore rehearsals and make them manually runnable. Verify integrity, restore into a separate destination, reconcile records and measure recovery time. Report backup creation and successful restore separately.
- Coordinate conflicting backup, migration and recovery operations for the same database. Continue unrelated builds and tests. Preserve applicable deletions during recovery and remove test copies after verification.

## Verify every backup automatically

Chain every scheduled, manual and pre-deploy backup to an isolated restore of that exact reference. Verify decryption, checksum, schema and migration version, referential integrity, account boundaries, grants, revocations and deletion records. Check counts and repeated plays against the snapshot manifest. Keep outbound delivery and job execution disabled. Record duration and recovery point. Destroy the temporary copy even after failure and alert on cleanup failure.

A checksum alone cannot pass the restore gate. Rehearse corruption, missing keys, outdated schemas and interrupted restores. Alert on any failure. Block the dependent rollout until a fresh valid backup passes. Keep older verified copies under retention. Before a real recovery identify post-snapshot writes, plan reconciliation and reapply later deletions before reopening access. Keep [staging refresh](server-operations.md#test-the-current-release-and-the-candidate) separate.
