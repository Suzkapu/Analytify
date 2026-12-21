# Backup and recovery

- Define backup, recovery, and restore testing for the new service.
- Preserve all saved stats and listening history during migration. Decide separately which other data to carry over.
- Test restoring a backup before switching over. Compare rankings by account, period, date, item and rank. Compare plays by account, time and track, including repeated plays and gaps.
- Stop the migration if records are missing, duplicated or assigned to the wrong account. Keep the original data recoverable.

The backup and recovery process is not finished yet.

## Automatic and manual backups

Plan a scheduled backup of each configured service database and a matching [Database backup button](github-actions.md). Start with a daily schedule and a fresh backup before a risky migration. Confirm the maximum acceptable data loss, restore time and retention period before enabling production. Exclude local-only device data.

- Take a consistent snapshot, encrypt it and store it outside the source database with restricted access. Keep keys separate. Do not upload database dumps to public Actions artifacts or print personal data in logs.
- Record an opaque backup reference, time, source environment, schema version, checksum and outcome. Alert on failures and overdue snapshots. Keep the last known good backup within the retention policy.
- Schedule isolated restore rehearsals and make them manually runnable. Verify integrity, restore into a separate destination, reconcile records and measure recovery time. Report backup creation and successful restore separately.
- Coordinate conflicting backup, migration and recovery operations for the same database. Continue unrelated builds and tests. Preserve applicable deletions during recovery and remove test copies after verification.
