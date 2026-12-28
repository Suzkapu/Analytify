# Run the server for sync and collecting

It keeps the rankings and plays of people who switched on sync, and asks Spotify every hour for those who switched on collecting. Both are off until someone switches them on. [Architecture](../explanation/architecture.md#how-devices-get-the-same-music) explains how it works.

## Settings

| Variable | Meaning |
| --- | --- |
| `ANALYTIFY_DATA` | The file with all data. It is created if it is missing. |
| `ANALYTIFY_LISTEN` | Where it listens, by default `127.0.0.1:8091`. |
| `ANALYTIFY_SPOTIFY` | Only for tests: a stand-in for Spotify at `http://127.0.0.1:<port>`. Any other address is refused. |
| `ANALYTIFY_FRIENDS` | `on` lets people become friends. Leave it out until reports can be handled, see [issue 223](https://github.com/Suzkapu/Analytify/issues/223). No page of the app uses it yet. |
| `TZ` | The time zone, such as `Europe/Vienna`. It decides which day a collected list belongs to. |

Try it with `ANALYTIFY_DATA=/tmp/analytify cargo run --package analytify-server`.

## Install or update it

Start the workflow **Sync server** on `main`. It runs all checks, builds the server and installs it next to the website. The website passes everything under `/api/` on to it. If a new version does not answer, the one before comes back. If nginx does not accept the change, the website stays as it was.

The settings are in `/etc/analytify-server.env`, the program in `/opt/analytify-server`, the data in `/var/lib/analytify-server/data`. After a change of `ANALYTIFY_LISTEN` start the workflow again, because nginx has to know it too.

## Take the data of the previous Analytify

Start the workflow **Old data**. It reads the old database, which it can't change, and hands the export straight to the server. The log shows only counts.

- Someone who already uses the new server gets their data at once. For everyone else it waits until they connect a device for the first time.
- It can run as often as needed. A second run has to say `New: 0 plays and 0 lists`. Then everything from the old database is there.
- Lists of today can still change in the old database. Run it once more on the day after the old service stopped.
- Whoever deleted their data on the new server does not get it back this way. For this the server keeps a mark of the older Spotify ID, also after they signed out everywhere.

## Backups

A copy is made every day in `/var/backups/analytify-server` and replaced after a week. Before it replaces an older copy, the server program reads all of it. If something is damaged, the older copies stay, the damaged one lies beside them as `unchecked`, and `systemctl status analytify-server-backup.service` shows that the copy failed. To try a copy yourself, run `/opt/analytify-server/server check <file>`. It only prints how much it could read.

The copies are on the same server, so they do not help if the server is lost. To go back to a copy, stop `analytify-server.service`, copy the file to `/var/lib/analytify-server/data`, give it to the user `analytify-server` and start the service.

The file and its copies contain what people listened to and the permissions to read more. Only the user of the server can read them, but they are not encrypted by the program. Keep them on an encrypted disk and never copy them to GitHub.

## Requests

All of them start with `/api/v1`. A device shows its key as `Authorization: Bearer <key>`. Changes need `Content-Type: application/json`, so that no other page can send them. A refusal has an `error` with a short name.

| Request | What it does |
| --- | --- |
| `POST /devices` with `access` | Asks Spotify whose access token this is and returns a `key` for the device. The token is not saved. |
| `DELETE /device` | Forgets this device. The music stays for the next one. |
| `GET /status` | Whether music is collected, when it was collected last and what stopped it |
| `GET /marks` | A mark for each month of saved music |
| `POST /parts/{generation}/{month}` | Takes the month of this device, or nothing, and returns everything there is of it |
| `PUT /collecting` with `client` and `refresh` | Starts collecting with a Spotify permission of its own |
| `DELETE /collecting` | Stops it and forgets the permission |
| `DELETE /data` | Deletes all music and friends of this account on the server and stops collecting |
| `GET /friends` | What others see of this person, their friends, open invitations and whom they blocked |
| `POST /friends` with `do` | Changes something about friends, see below |

`do` is one of these. Without `ANALYTIFY_FRIENDS` the answer is always `switched-off`.

| `do` | Also needs | What it does |
| --- | --- | --- |
| `introduce` | `name`, maybe `picture` | Sets what others see. Nobody can invite or accept without it. |
| `invite` | | Returns a `link` for one person, valid for seven days. At most 20 are open at a time, and at most 100 are made in a week. |
| `renew`, `cancel` | `id` of the invitation | Replaces an invitation with a new `link`, or ends it |
| `look`, `accept`, `decline` | `link` | Shows who sent it, or answers it. The server only takes the secret, the app has to build an address around it. |
| `remove`, `block`, `unblock` | `id` of the person | Ends a friendship or all contact, or allows contact again |

`GET /health` answers `ok`.

There is room for 32 MB of music per account and 256 MB for all together. After that new music from devices is refused with `full`. Reading and collecting go on.

`problem` in the status is one of these:

| Name | What happens next |
| --- | --- |
| `reconnect` | Nothing until the person allows it again. Spotify ends every permission after six months. |
| `denied` | Asked again after a day |
| `used-up` | Asked again after six hours |
| `later` | Asked again after five minutes |

Spotify does not say for which app an access token was made. Someone who tricks a person into using another app could therefore read what this server has of them, just as they could read their Spotify account.
