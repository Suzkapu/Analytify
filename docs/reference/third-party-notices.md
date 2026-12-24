# Third-party review plan

Use the [repository licence](../../LICENSE) and [FOSS review](../../.agents/skills/analytify-foss/SKILL.md) before introducing a dependency and before distributing each target. This page defines the inventory. It is not a completed list of notices.

The [list of libraries](../../apps/client/public/licences.txt) covers everything from `Cargo.lock` that ends up in an app, and the parts of the Android and Windows packages that come from elsewhere. It is written by `tools/notices` and shown under Legal & Privacy. The AppImage also contains system libraries of Ubuntu 22.04. Their copyright files are inside it under `usr/share/doc`, put there by `deploy/system-notices.sh`.

For each release, record one entry per shipped component or asset and licence choice.

| Record | Evidence |
| --- | --- |
| Identity | Package or asset, version, upstream URL, exact source revision and modifications |
| Scope | Target, enabled features, direct or transitive dependency, build-only tool, linked library, bundled file or external service |
| Rights | SPDX expression, licence text, exceptions, selected alternative, copyright and attribution |
| Obligations | Compatibility rationale, notices, corresponding source and installation instructions where required |
| Runtime | Local storage, outbound requests, telemetry defaults and how to disable optional behaviour |
| Delivery | Location in the package, source offer for that release, unresolved conditions and verification date |

Inspect fonts, icons, Figma assets, native libraries and web bundles as well as Cargo dependencies. Keep external services, Spotify artwork and trademarks separate from the open-source code licence. Verify that a recipient can actually find the notices and retrieve the matching source without credentials. Never include secrets or private data in source archives.
