---
name: analytify-foss
description: Review Analytify dependencies, assets, packaging and hosted builds for FOSS status, AGPL compatibility, source delivery and local defaults without unnecessary tracking or blanket cookie prompts.
---

# FOSS and local defaults

Run the relevant checks for a dependency proposal. For a release, review the actual artifacts and first-run behaviour as separate questions. Start with the [repository licence](../../../LICENSE), [notice inventory](../../../docs/reference/third-party-notices.md) and [first-visit requirements](../../../docs/reference/privacy.md#first-visit-without-a-blanket-cookie-banner).

## Can we use and redistribute it?

1. Identify exact versions and enabled features by target from manifests, lockfiles, vendored code and package contents. Include transitive and native libraries, generated code, web bundles, fonts, icons, Figma assets, build tools and remotely loaded content. Distinguish tools from code incorporated into the output.
2. Read upstream licence files and notices for that revision. Compare with [SPDX](https://spdx.org/licenses/) and the [Open Source Definition](https://opensource.org/osd). Record the selected alternative for OR, cumulative duties for AND and the precise effect of WITH exceptions. Flag missing, custom or conflicting grants. Free of charge and public source alone do not prove FOSS status.
3. Evaluate the actual combination, linking, modification, redistribution and network use against the project grant and [AGPLv3 text](https://spdx.org/licenses/AGPL-3.0-only.html), particularly sections 4–6 and 13. Confirm version terms from the grant. Do not infer an or-later choice from boilerplate. Separate external APIs and trademark permissions from software licences.
4. Check attribution, licence copies, notices of changes, corresponding source and applicable installation information. For a modified network program check the prominent remote source offer. Verify access to the matching revision and build instructions from a clean session without private credentials. Keep secrets and user records out of the archive.
5. Report target, component, evidence, licence choice, obligations, compatibility rationale and missing action. For unresolved cases suggest an existing compatible alternative or omission. Never silently add or replace a dependency.

## Can the first visit stay free of a blanket consent banner?

Inspect a clean profile before interaction. Check actual device reads and writes, network initiators, response headers, service workers, embedded content and dependency defaults. Include telemetry, crash reporting, font delivery and prefetching. Distinguish website delivery from optional provider requests. Prefer locally served licensed assets and omit unnecessary trackers.

Repeat after refusal, reload, each separate opt-in, combined opt-ins, withdrawal, logout and account change. An SDK that sends an identifier at startup already fails the project default even if its licence is permissive. Check both the absence of requests before permission and the absence of retries after withdrawal.

For each operation document purpose, necessity, recipient, lifetime, evidence and user control. Apply [Austrian DSB guidance](https://dsb.gv.at/faqs/datenschutz-cookies) and the [legal review](../analytify-legal/SKILL.md). If optional access requires consent, remove it or defer it until a valid informed choice. Preserve a clear privacy notice. Report unknown behaviour as unverified. A licence check alone cannot justify omitting a consent prompt.

## Review automation separately

Follow the [dependency review](../../../docs/how-to/dependency-review.md). Check each bot and workflow action for licence, hosted service terms, cost boundaries, permissions, source pin and data access. Check every member of grouped updates. Keep custom automation and tests in Rust. Flag new tools for explicit review before adoption.
