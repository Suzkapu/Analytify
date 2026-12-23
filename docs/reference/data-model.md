# Data model

Proposed records for Stats and History up to 0.1.0, together with the rules for importing data from the previous app. Nothing here is stored yet. The website reads the current lists from its source and keeps no rankings or plays.

The names describe records, not final table names. The local database and the server use the same fields, so sync never has to translate. The storage library is still open. See the [tech stack](tech-stack.md).

## Why not reuse the previous database?

Its main idea stays. Rankings and individual plays are separate records, and each song is described once. It cannot answer these questions, and most of the answers cannot be added afterwards.

| Previous app | What goes wrong | New rule |
| --- | --- | --- |
| Spotify IDs are the primary keys and no record names its source | A second source would mix with Spotify data | Every record belongs to a source |
| If loading places 51 to 100 fails, the shorter list is saved without a note | A song seems to have dropped out | Save the completeness with every ranking |
| One ranking per day and period, with a fixed time of 01:00 | The real capture time is lost and a later capture replaces the earlier one | Save the instant and keep each capture |
| Repeated songs are removed and the rest is numbered again | The saved place can differ from the place at Spotify | Keep the place the source reported |
| The server saves genre points and the browser saves percentages in the same column | Values from two days may not be comparable | Calculate shares when they are shown |
| Missing recording times are not saved | “Nothing played” and “not recorded” look the same | Save the time ranges that were covered |
| Deleting a song from the catalogue deletes its plays | A cleanup mistake could remove history | A song with rankings or plays cannot be deleted |

## Records

| Record | Fields | Rules |
| --- | --- | --- |
| Profile | Own ID | The owner of everything below. It exists without an online account. |
| Connection | Profile, source, verified ID at the source | One verified ID belongs to one profile. Tokens are stored elsewhere and never synced. |
| Item | Source, kind (song, artist or album), ID at the source, name, picture, link, optional ISRC | Unique by source, kind and ID. Songs keep the order of their artists. Never merge items from two sources by name. |
| Ranking | ID, profile, source, kind, period, captured instant in UTC, precision, time zone, completeness, basis, origin | Saved as a whole and unchanged afterwards. |
| Ranking entry | Ranking, place, place at the source, item | Each place occurs once per ranking. |
| Play | ID, profile, source, item, instant in UTC, time zone, meaning of the instant, precision, optional listening time, origin | The same song at two times is two plays. |
| Coverage | Profile, source, category, start, end, result | Says what was recorded. Everything outside is unknown, not empty. |
| Deletion | ID of the removed record, instant | Stops an older device from bringing the record back. |
| Storage rule | Source, category, allowed or not, longest duration | No rule means the category is not saved. |

Some fields only allow fixed values.

- **Completeness** is complete, partial or unknown. Only complete rankings can say that a song dropped out.
- **Basis** says whether the source reported the ranking or Analytify calculated it from plays. Never compare the two with each other.
- **Origin** is this device, automatic collection, a file or the previous app.
- **Precision** is exact or day only. Show a day-only ranking without a time.
- **Meaning of the instant** is start, end or unknown. Sources differ here. A tolerance for finding the same play twice has to take this into account.

Rows get their ID on the device that creates them. Sending the same row again changes nothing. The day shown in the app follows from the instant and the time zone saved with it, so travelling does not move old entries to another day.

Playlists, friends, shares, comparisons and leagues get their own records together with their feature. Settings stay outside this model.

## What the current code still needs

The types in `crates/core` already separate rankings from plays and mark gaps. The Spotify adapter returns an error when a page is missing, so a partial list never looks complete. Before 0.0.4 saves anything, these points need to change.

| Today | Needed for saving |
| --- | --- |
| `Ranking` has a local day | Captured instant, time zone, source, completeness and basis |
| `Moment` has a local day and minute | The instant in UTC as well. Two plays within one minute must stay distinct |
| `PlayLog` lists gaps as whole days | Coverage with a start and an end, because a source can miss a few hours |
| A Spotify play uses its timestamp as the ID | An own ID, plus source, song and timestamp to recognise a repeated delivery |
| Items without a Spotify ID fall back to their address or name | Keep an address as the ID. Do not save an item that only has a name as if it were verified |
| `Capabilities` covers history, saved rankings and analysis | A separate answer per category on whether and how long it may be saved |

## Import from the previous app

Move rankings, plays and the account mapping they need. People set up friends, shares, leagues and settings again. Leave the previous database unchanged and read from an isolated restore of its [backup](../how-to/backup-and-recovery.md).

The import stays disabled until the [permitted uses](../explanation/decisions/README.md#which-data-can-we-use) are settled. It is unclear whether Spotify's [Developer Terms](https://developer.spotify.com/terms) allow keeping listening history and old rankings with the user's agreement. The backup needs a deletion date in either case.

| Previous data | Import |
| --- | --- |
| `users.verified_spotify_id` | Find the owner. Import only after that person has signed in to the new app and agreed. Skip profiles without a verified ID. The previous app saved Spotify's `id`, so compare with that field even if the new connection uses `account_id`. |
| `stats_snapshots` with songs or artists | One ranking per kind. Origin is the previous app, basis is reported by the source and the place at the source is unknown. |
| Snapshot day | Keep the day. Set the precision to day only instead of using 01:00. |
| Completeness | Unknown for every imported ranking, because the previous app did not record failed pages. |
| `stats_snapshots` without entries | Look for the same profile, period and day in `user_top_tracks_history` and `user_top_artists_history`. If nothing is there, import no ranking. |
| Rankings that only exist in those two tables | Import them as well. |
| Both tables have the day and differ | Stop and report the difference. Do not pick one silently. |
| `listening_history` | One play per row. The meaning of the instant is unknown. |
| Two plays of one song less than two seconds apart | Import both and mark them as a possible repeated delivery. |
| `tracks`, `artists`, `albums` | Only items that an imported ranking or play refers to. |
| `stats_snapshot_genres` | Leave out. The column holds two different units. |
| `listening_history_checkpoints`, `sync_job_runs` | Use them to describe coverage where they prove it. Otherwise coverage is unknown. |

Rankings of people who never enabled Cloud Backup only exist in their browser. The database backup does not contain them.

### Run the import

1. Restore the backup into an isolated database and compare the row counts with its manifest.
2. Do a dry run. Compare rankings by profile, period, day, song and place. Compare plays by profile, time and song.
3. Stop if a record is missing, duplicated or belongs to nobody. Report counts and IDs of failed rules, never listening data.
4. Import one profile per transaction. Running it again adds nothing.
5. Delete the restored copy. Delete the backup on its agreed date.

Test all of this with invented records. A person has to run the import on real data. The Developer Terms do not allow entering Spotify content into AI-assisted development tools.

## Check before building

- The same import twice gives the same rows.
- A song played at 09:00 and 09:04 stays two plays after an interrupted transfer.
- A missing second page never creates a ranking marked as complete.
- A ranking calculated from plays is not offered for comparison with a reported one.
- Data from two sources with the same song ID stays separate.
- A category without a storage rule leaves no row behind.
