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
