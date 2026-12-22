---
name: analytify-release
description: "Plan or assess Analytify rollout, deployment compatibility, telemetry, rollback, restore and release readiness."
---

# Release and monitoring

Start with [the project plan](../../../docs/how-to/release.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Identify the release artifact, commit, configuration, client versions and schema compatibility. Separate producing a releasable build from authorising distribution. For a planning request use a rehearsal on paper.

1. Choose a strategy by failure cost. Rolling updates require mixed versions to coexist. Blue/green needs a switchable environment. A canary needs a meaningful comparison group. Avoid shadowing writes or personal listening data into another environment.
2. Test current and previous clients with the new service. Verify upgrade, offline start, sign-in return, sync replay and recovery. Confirm whether reverting the binary can read newly written data.
3. Define a baseline, observation window and stop decision before rollout. Watch latency, traffic, errors and saturation alongside sync backlog, failed refreshes and age of the last successful collection. Use aggregate signals without private listening details.
4. Pause on account leakage, duplicate records or data loss. For regressions compare the candidate with the baseline, isolate the affected artifact and use the tested rollback path. Require a verified restore before any incompatible data reversal.

Example: background work falls behind while HTTP requests still succeed. Check the oldest pending job and last successful collection. Keep local Stats usable and avoid replaying writes blindly.

Return release evidence, untested targets, stop conditions, recovery steps and remaining risks. Never infer a successful deployment from a green build.

## Release evidence

Require the results for the [release stage](../../../docs/how-to/build.md#required-results-by-release-stage) against the exact artifact revision. From 0.1.0 that means complete unit, integration and system results, including patches. Verify [manual GitHub controls](../../../docs/how-to/github-actions.md) use the same release gates. Run independent packaging and compatible deployments in parallel. Queue conflicting changes to one resource. Check backup creation, isolated restore and rollback separately.

Review the [legal evidence](../analytify-legal/SKILL.md) and [licence and storage checks](../analytify-foss/SKILL.md). Distinguish machine-collected evidence from human decisions.

## Promote a tested batch

Trace included issues through squash summaries into release notes. Verify the results required for the release stage, including patches. Follow the [live switch](../../../docs/how-to/server-operations.md#switch-live-traffic-without-a-planned-outage). Check current and candidate digests on independent test copies, fresh backup and isolated restore for each rollout, scheduler ownership, connection draining, rollback after new writes and delayed schema removal. Never promote staging data.

## Sources

Course basis (PDF page numbers where given) — TCD3 CI-CD pp. 6–9 and Deployment & Monitoring pp. 2–14.

[Google SRE · Canary releases](https://sre.google/workbook/canarying-releases/) · [Google SRE · Monitoring](https://sre.google/sre-book/monitoring-distributed-systems/)
