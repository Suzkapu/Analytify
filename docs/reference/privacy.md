# Legal and privacy requirements

These requirements are not finished yet.

- AGPL v3 license.
- Conform with international, EU, and Austrian law.

## Privacy

- show what is saved here, what is synced and who has access to each shared item
- keep local use, personal sync, sharing and unattended Spotify access separate. Ask before enabling each one and show what stops when you turn it off
- signing out ends the session and unregisters this device for personal notifications. Keep accounts separate when switching
- pausing sync stops transfers. Deleting synced data is a separate action. Show the affected categories and prevent an older device from restoring deleted entries
- distinguish clearing temporary files from deleting saved rankings and history. Show the scope and ask before deleting data
- disconnecting Spotify stops collection and removes credentials. Explain the effect on stored data and active features before confirmation
- review retention periods, required deletion, export and Spotify permissions before implementation

## Data and security

- Store app data locally by default. Optional sync and online features require the user to choose those services.
- Choose secure storage for server secrets and user tokens, including key rotation and recovery. Never put private keys in Git or client apps.
- Enforce access to private sharing, friends, Song League, and administration on the server and through Supabase policies where applicable.

## First visit without a blanket cookie banner

The design goal is to make the first visit usable without a consent dialog. Check the actual reads, writes and network requests on every supported client. A local database, a free licence or the absence of cookies alone cannot establish that the flow is exempt.

1. On a clean visit serve the UI and its own licensed assets. Keep optional analytics, third-party embeds, tracking, remote fonts, sync, background collection and push registration off. Check hosting logs and server-set cookies as well.
2. Before accessing device information, record the purpose, duration and whether it is strictly necessary for a service explicitly requested or needed solely for transmission. Cover cookies, local storage, IndexedDB, caches, service workers, native SDKs and identifiers. Check individual operations, including reading an existing value.
3. For optional access requiring consent, explain the specific purpose and recipients at the relevant action. Offer an equally accessible refusal, wait for an affirmative choice and make withdrawal as easy. Leave the unrelated app usable. Remove the operation if it cannot be gated.
4. Explain the connection to Spotify before sign-in. Spotify requests and website delivery involve external communication even with sync off. OAuth permission does not settle the legal basis for later processing.
5. Check fresh visit, refusal, reload, each separate opt-in, combined opt-ins, withdrawal, logout and account switch. Compare network and storage traces with the inventory. Verify that pending sends stop and document deletion or justified retention.

Use [Austria’s TKG 2021 §165(3)](https://www.ris.bka.gv.at/GeltendeFassung.wxe?Abfrage=Bundesnormen&Gesetzesnummer=20011678&Paragraf=165&ShowPrintPreview=True), the [DSB cookie FAQ](https://dsb.gv.at/faqs/datenschutz-cookies) and [EDPB guidance on device access](https://www.edpb.europa.eu/system/files/documents/2024-10/edpb_guidelines_202302_technical_scope_art_53_eprivacydirective_v2_en_0.pdf). Assess the [GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng/) separately for personal data. Keep an accessible privacy notice even without a banner. Recheck after changes to dependencies, hosting or providers.

For each release use the [legal review](../../.agents/skills/analytify-legal/SKILL.md) and [FOSS review](../../.agents/skills/analytify-foss/SKILL.md). Keep uncertain cases open until the relevant evidence is available.
