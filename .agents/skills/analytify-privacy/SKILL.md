---
name: analytify-privacy
description: "Review Analytify sign-in, privacy, consent, account isolation, sharing permissions and provider data boundaries."
---

# Access and privacy

Start with [the project plan](../../../docs/reference/privacy.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Map actor, verified account, resource, action, purpose, recipient and lifetime. Distinguish application identity, user identity and permission to access an individual item. Check current provider terms before treating public access or storage as permitted.

- For login, trace the system browser, registered callback, PKCE, request binding, expiry, cancellation and credential removal. Keep secrets and personal data out of client builds, examples and logs.
- For each online action check the server decision and any direct database policy. Default to denial without an active grant. A hidden button or friendship alone cannot authorise private reads. Keep privileged keys on trusted infrastructure.
- Separate login, sync, unattended collection, sharing and notification choices. Explain what remains after revoking access, deleting synced data or disconnecting. Check local caches, pending work and device subscriptions.
- Use isolated synthetic accounts for checks. Include owner, named recipient, unrelated user and formerly authorised recipient. Repeat the check after blocking, switching accounts and revocation.

Example: revoking a playlist share must stop future reads and scheduled updates. Explain that a separately saved Spotify copy can remain. Report action, expected policy, observed evidence and remaining exposure. Mark unverified provider or legal questions explicitly.

## First visit

Check [device access before interaction](../../../docs/reference/privacy.md#first-visit-without-a-blanket-cookie-banner), after refusal and after withdrawal. Local storage also needs review. Keep optional traffic off until a deliberate choice. Refer contractual and statutory questions to the [legal review](../analytify-legal/SKILL.md) and dependency defaults to the [FOSS review](../analytify-foss/SKILL.md).

## Production and test separation

Trace the [one-way export](../../../docs/how-to/server-operations.md#test-the-current-release-and-the-candidate). Verify purpose, permitted fields, re-identification risk, expiry, deletion, credentials and network isolation. Use synthetic data when in doubt. Check that staging cannot deliver messages, mutate a provider account or write back. Keep real restore rehearsals inside the restricted recovery boundary.

## Sources

Course basis (PDF page numbers where given) — UEN Design Principles & Patterns pp. 69–79, 89–94 on constraints, mental models and deceptive choices. Technical security controls come from the external references.

[IETF · OAuth security practices](https://www.rfc-editor.org/rfc/rfc9700.html) · [OWASP · Authorisation](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html) · [Supabase · Access policies](https://supabase.com/docs/guides/database/postgres/row-level-security)
