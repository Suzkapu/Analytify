# Legal and privacy requirements

These requirements are not finished yet.

- AGPL v3 license.
- Conform with international, EU, and Austrian law.
- Offer the first public release in the whole EU to people aged 16 and over. Check national consumer and privacy rules before publication.

## Legal and Privacy screen

Open **Legal & Privacy** from Login, the footer or **Settings → Legal & Privacy**. Make the same information available without an account. Start with a short answer to each question and let people open the full text. Show the effective date, version and a way to ask for help.

| Question | What the page needs to explain |
| --- | --- |
| Who runs Analytify? | Operator details, required legal notice, contact and privacy contact. Include the data protection officer where applicable. |
| What stays on my device? | Local preferences, session information, saved data, storage duration and how to clear each category. Explain website delivery and hosting logs separately. |
| What does Spotify receive? | What connecting does, permissions requested, when data is refreshed and what disconnecting stops. Link to the provider’s terms and privacy notice. |
| What changes if I turn on an online feature? | Explain sync, automatic collection, invitations, sharing and notifications separately. Show who receives which data and what remains after revocation. |
| What choices do I have? | Link to **Privacy & data** for access, export and deletion. Explain correction, restriction, objection, withdrawal, applicable portability rights and complaints. Provide a contact route without login. |
| What rules apply? | Full terms, acceptable use, reporting, appeals, service limits, account closure and changes to the terms. Keep optional choices separate from accepting the terms. |
| Where is the code? | Link to the matching source, project licence and [third-party notices](third-party-notices.md). |

For each purpose in the full privacy notice identify the data and its source, legal basis, applicable legitimate interests, recipients, retention period or criteria, international transfers and safeguards. Explain required versus optional data, the consequences of refusal and any applicable automated decisions. Check the [GDPR information duties in Articles 12–14](https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng/) and Austrian requirements against the actual operator and service before publication.

For example, the sync summary could read “Sync copies the data you select to your account so you can use it on another device. Turning sync off stops transfers. You can delete the online copy separately.”

This is the content plan. Operator details, processors, legal bases and retention periods must be verified before publishing the actual notices.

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

### What the website does today

The browser tests in `apps/client/tests/privacy` compare this list with a real visit. They fail if the website leaves something else behind or asks another address.

A first visit loads the app from its own address and keeps a copy of it for use without a connection. It sets no cookies, asks no other address and saves nothing about the person. Reading the legal page adds nothing.

| Name | Where | What it is for | When it appears | How long |
| --- | --- | --- | --- | --- |
| `analytify-app` | Browser cache | The files of the app, so that it opens without a connection | First visit | Until the person deletes the website's data |
| `analytify.sample` | Tab | Remembers that the sample is open | Opening the sample | Until the tab is closed or the sample is left |
| `analytify.preferences` | Device | Appearance and other settings | Changing a setting | Until everything is deleted in Settings |
| `analytify.start` | Device | Colours of the start, before the app has loaded | Changing a setting | Like the settings |
| `analytify.agreement` | Device | Version and time of accepting the terms | Accepting the terms | Until everything is deleted in Settings |
| `analytify.spotify.client` | Device | Client ID for Spotify | Accepting the terms | Until everything is deleted in Settings |
| `analytify.spotify.draft` | Tab | Client ID while it is typed | Setting up Spotify | Until the sign-in |
| `analytify.spotify.pending` | Tab | Recognises the answer from Spotify | Going to Spotify | Until the answer arrives |
| `analytify.spotify.session` | Tab | The sign-in at Spotify | Signing in | Until signing out or closing the tab |
| `analytify-answers` | Database | Last state of playlists, rankings and recent plays | Signing in | The content until signing out. The empty database stays until the person deletes the website's data |
| `analytify.answers` | Device | Remembers that this database exists | Signing in | Until everything is deleted in Settings |
| `analytify` | Database | Rankings and plays over time | Turning on sync or automatic collection | The content until it is deleted in Settings. The empty database stays until the person deletes the website's data |
| `analytify.saved` | Device | Remembers that this database exists | Turning on sync or automatic collection | Until everything is deleted in Settings |
| `analytify.online` | Device | For each account the choice for sync and the key of this device for the server | Turning on sync or automatic collection | The key until signing out, the choice until everything is deleted in Settings |

These other addresses are asked, all of them only after the person connects Spotify:

| Address | What for |
| --- | --- |
| `accounts.spotify.com` | Signing in and renewing the sign-in |
| `api.spotify.com` | Playlists, rankings and recent plays |
| `i.scdn.co` | Covers and pictures of artists, from Spotify. Some pictures come from other addresses that end with `scdn.co` |

The server for sync and collecting has the same address as the website. Opening its settings only asks whether it is there. Rankings, plays and the Spotify ID go to it once someone turns on sync or collecting, and [how the server keeps them](../how-to/sync-server.md) is described separately. Whether each entry is exempt from consent is a legal question and still open, and so is what the web server logs.

## Do we need an agreement control?

Planning review for a public Spotify-connected app in Austria and the EU, checked 22 December 2026. The operator, distribution model and final contract text still need review.

**Keep explicit acceptance on the setup screen.** Provide the agreement in a readable, downloadable form next to the action. Proposed German copy is **Bedingungen akzeptieren und mit Spotify verbinden**. Explain the effect directly above it. Let users read the privacy notice and leave without accepting. A separate access page, checkbox or slider would add an extra step. Keep the action unambiguous and allow its label to wrap. If the agreement has already been accepted for this account and version, use **Mit Spotify verbinden** for reconnect. Recheck the account and version before granting service access.

- [Spotify Developer Terms](https://developer.spotify.com/terms), section V.11–12, updated 8 December 2026, require an enforceable end-user agreement and specify minimum clauses. Cover Spotify warranties, modification and reverse engineering restrictions, developer responsibility and Spotify's enforcement rights, subject to mandatory law. Display the privacy policy before installation or registration, including on the distribution page. The cited clauses specify agreement without prescribing a particular widget. Check the [transition notice](https://developer.spotify.com/blog/2026-12-08-updates-to-spotify-for-developers) for existing developers from 7 January 2027. Verify the applicable version for the operator before launch.
- In Austria [ABGB §863](https://www.ris.bka.gv.at/NormDokument.wxe?Abfrage=Bundesnormen&Gesetzesnummer=10001622&Paragraf=863) covers declarations by words or sufficiently clear conduct (text effective 1 January 1917). Where applicable, [ECG §11](https://www.ris.bka.gv.at/NormDokument.wxe?Abfrage=Bundesnormen&Gesetzesnummer=20001703&Paragraf=11) requires terms that users can store and reproduce (effective 1 January 2002). Check actual incorporation, wording, consumer rights and any paid ordering flow separately.
- Separate agreement, Spotify authorisation and any personal-data consent. Identify the lawful basis for each purpose under [GDPR Articles 5–7 and 12–13](https://eur-lex.europa.eu/eli/reg/2016/679/oj/eng) (applicable from 25 May 2018). Where consent is used, make the purpose clear, voluntary and independently withdrawable. See [EDPB guidance](https://www.edpb.europa.eu/sme/be-compliant/process-personal-data-lawfully_en). Optional sync, collection, sharing and push stay off until individually requested. Reassess storage under [TKG §165(3)](https://www.ris.bka.gv.at/NormDokument.wxe?Abfrage=Bundesnormen&Gesetzesnummer=20011678&Paragraf=165) (effective 1 November 2021).
- Keep evidence proportionate. Define the agreement version, language, action and time, bind it to a verified subject where required and decide retention before collecting it. The local path must not silently open a cloud account. Do not count Spotify consent, passive use, an already checked control or a privacy notice as acceptance of Analytify's terms.

This is a proposed interaction. Obtain review of the final wording and evidence model before public distribution. A personal client ID alone does not settle [public access or permitted data uses](../explanation/decisions/README.md#which-data-can-we-use).
