# Run the server of the Song League

It lets friends in by link and receives the plays of their scrobblers and counts the points. [Architecture](../explanation/architecture.md#the-song-league-is-an-app-of-its-own) explains the rules. It has been running on the server of the website since 27 December 2026.

## Settings

| Variable | Meaning |
| --- | --- |
| `SONG_LEAGUE_DATA` | The file with all data. It is created if it is missing. |
| `SONG_LEAGUE_LISTEN` | Where it listens, by default `127.0.0.1:8090`. |
| `SONG_LEAGUE_ADDRESS` | The public address, only for `link`. |
| `TZ` | The time zone of the league, such as `Europe/Vienna`. It decides which day a play belongs to and when a round begins. |

## Try it

```sh
export SONG_LEAGUE_DATA=/tmp/song-league SONG_LEAGUE_ADDRESS=http://localhost:8090
cargo run --package analytify-song-league-server -- link
cargo run --package analytify-song-league-server
```

Then start the app with `dx serve --web --package analytify-song-league`. It passes requests for `/api` on to the server. For a link that opens there, set `SONG_LEAGUE_ADDRESS` to its address, by default `http://localhost:8080`.

`link` prints an invitation for the owner. Run it while the server is stopped, because only one program may open the file. If the owner loses their device, the same command lets them in again.

## Install or update it

The workflow **Song League** installs the server and the app next to the website, or updates them. Do not start it while the website is being published, because both use the same server.

1. Point the new address at the server of the website.
2. Start the workflow on `main` with the address. It adds HTTPS with the Certbot of the server. If the address leads elsewhere, nothing changes. If a new version does not answer, the one before comes back.
3. Run `sudo /opt/song-league/link.sh` on the server and open the invitation it prints. It is for the owner. The workflow does not show it, because its logs are public.

To install it on another server, `deploy/pack-song-league.sh` builds the server and the app into `target/song-league.tar.gz`. The package installs both on a Linux server that runs systemd and nginx, next to its other websites:

1. Point the new address at the server.
2. Build the package on a system that is not newer than the server and has the same kind of processor. Copy it over and unpack it.
3. Run `sudo ./install.sh league.example` with the new address in the unpacked folder. For an update run the same command again. If the new version does not answer, the one before comes back.
4. Run `sudo ./https.sh league.example`, or add HTTPS for the address in another way. The app only works over HTTPS.
5. Run `sudo /opt/song-league/link.sh` and open the invitation it prints. It is for the owner.

The settings are in `/etc/song-league.env`. Whoever changes `SONG_LEAGUE_LISTEN` later also has to change it in `/etc/nginx/sites-available/song-league`. A copy of the data is made every day in `/var/backups/song-league` and replaced after a week. Before it replaces an older copy, the server program reads all of it. If something is damaged, the older copies stay, the damaged one lies beside them as `unchecked`, and `systemctl status song-league-backup.service` shows that the copy failed. `/opt/song-league/server check <file>` tries a copy by hand. The copies are on the same server, so they do not help if the server is lost. To go back to a copy, stop `song-league.service`, copy the file to `/var/lib/song-league/data`, give it to the user `song-league` and start the service.

What the package takes care of:

- A web server in front of it has to speak HTTPS, serve the app and pass `/api/` and `/1/` on. Every other address has to lead to the `index.html` of the app. Browsers only keep the session over HTTPS. Its logs must not contain the headers `Authorization` and `Cookie`.
- The web server has to limit how often one address may ask, because the server itself does not.
- Run it as a user of its own, with a data file that nobody else can read.
- Back up the data file. It contains names and what people listened to. It is safe to copy while the server runs, a last line that was cut off is dropped. Older copies must not be kept, because the page for joining promises that.

## Requests

The app uses `/api/v1`. Changes need `Content-Type: application/json`, so that no other page can send them. A refusal has an `error` with a short name.

| Request | Who | What it does |
| --- | --- | --- |
| `POST /invitations/look` | Anyone with a link | Says who invites |
| `POST /join` | Anyone with a link | Joins and starts a session |
| `GET /me`, `POST /sign-out` | Member | Own name and state of the scrobbler |
| `GET /members` | Member | Names of all members |
| `GET /league` | Member | Picks, standings and the songs that can be picked |
| `POST /league/picks` | Member | Picks the song with the ID `song` for this week |
| `POST /scrobbler-key`, `DELETE /scrobbler-key` | Member | Makes a new key or removes it |
| `DELETE /members/{id}` | Member for themselves, owner for others | Deletes a member with all plays |
| `POST /invitations` | Owner | Makes a link, with `member` for a lost device |

Scrobblers use `POST /1/submit-listens` and `GET /1/validate-token`, as at ListenBrainz. `GET /health` answers `ok`.
