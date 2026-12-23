---
name: analytify-test-doubles
description: "Choose stubs, fakes, spies or mocks for Analytify dependencies and diagnose flaky tests involving clocks, Spotify, persistence or retries."
---

# Test doubles

Start with [the project plan](../../../docs/how-to/test.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Identify the dependency that makes the test slow, unstable or hard to observe. Prefer a small real value or deterministic collaborator first. Put a narrow adapter around outside types that need substitution.

| Need | Choose | Example |
| --- | --- | --- |
| Required but unused argument | Dummy | Unread display label |
| Predetermined indirect input | Stub | Provider returns a rate limit then a page |
| Working simplified state | Fake | In-memory repository with the same uniqueness rules |
| Record a relevant effect | Spy | Capture notification recipients |
| Enforce an interaction contract | Mock | No remote write after access is revoked |

Check the resulting state first. Verify exact calls or order only when the ordering or count is a requirement. Avoid chained mocks, unused expectations, real sleeps, live accounts and global clocks. Run shared contract cases against both the fake and the isolated real adapter for claims about persistence.

## Retry example

Arrange a controlled clock, a pending job and a provider stub that initially fails. Revoke consent before advancing to the next due time. Act by processing due work. Assert that no provider request was made after revocation. In separate tests allow a retry and check that one result is stored.

For intermittent failures capture seed, time zone, test order and concurrency. Reproduce isolated and under parallel load, then vary one factor at a time. A passing rerun alone does not close the issue.

## Sources

Course basis (PDF page numbers where given) — TCD3 Test Doubles pp. 2–5, 10–21, 24 and Unit Testing pp. 9–16.

[Martin Fowler · Mocks and stubs](https://martinfowler.com/articles/mocksArentStubs.html) · [Rust Book · Test organisation](https://doc.rust-lang.org/book/ch11-03-test-organization.html)
