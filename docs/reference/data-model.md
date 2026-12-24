# Data model

What a saved ranking or play contains and how data from the previous app becomes one. [How data is kept](../explanation/architecture.md#how-data-is-kept) explains the rules around it. The shapes are in `crates/storage/src/record.rs`, and the code decides if this page differs.

Saving is not switched on in the app yet.

## Records

Every record belongs to one account at one source. An account is the permanent ID that the source offers for linking accounts. At Spotify that is [`account_id`](https://developer.spotify.com/documentation/web-api/reference/get-current-users-profile).

| Record | Fields |
| --- | --- |
| Ranking | List (songs or artists), period, time, completeness, basis, origin and the IDs from first place to last |
| Play | Song, time and origin |
| Coverage | Start, end and whether that time was recorded or is a gap |
| Item | Description of a song, album or artist that a ranking or play refers to |
| Deletion | The removed record and when it was removed |

- **Time** is the instant in UTC with the local offset at that moment, so travelling does not move old entries to another day. If only the day is known, the record says so.
- **Completeness** is complete, partial or unknown. Only a complete ranking proves that a song was not in it.
- **Basis** says whether the source reported a ranking or Analytify calculated it. The two are never compared with each other.
- **Origin** is this device, the server, a file or the previous app.

## Why not reuse the previous database?

It keeps rankings and plays apart and describes each song once. That idea stays. It does not answer these questions, and most of the answers cannot be added afterwards.

| Previous app | What goes wrong |
| --- | --- |
| No record names its source | A second source would mix with Spotify data |
| If loading places 51 to 100 fails, the shorter list is saved without a note | A song seems to have dropped out |
| One ranking per day and period, saved with 01:00 as its time | The real time is lost and a later list replaces the earlier one |
| Repeated songs are removed and the rest is numbered again | A saved place can differ from the place at Spotify |
| Genre points and percentages share one column | Two days may not be comparable |
| Missing recording times are not saved | “Nothing played” and “not recorded” look the same |

## Import from the previous app

Rankings, plays and the account mapping they need move over. People set up friends, shares, leagues and settings again. `crates/legacy` reads the old tables without changing them and writes one archive per account.

| Previous data | Result |
| --- | --- |
| Profile without a verified Spotify ID | Left out, because nobody knows whose it is |
| Ranking of a finished day | Imported with unknown completeness and the real time if the older table has it, otherwise only the day |
| Empty ranking | Filled from the older table if that has the day, otherwise counted and left out |
| Both tables have the day and the lists differ | Both are kept and counted |
| List with missing or repeated places | Counted and left out |
| Day that can still change | Waits for the next run |
| Play | Imported. Plays of one song less than two seconds apart are all kept and counted |
| Recording times | Unknown, because the old checkpoints do not prove that nothing was missed |
| Genres | Left out |

Rankings of people who never enabled Cloud Backup exist only in their browser. The old database does not contain them.

### Before the first real import

- Settle which data [may be kept](../explanation/decisions/README.md#which-data-can-we-use). It is unclear whether Spotify's [Developer Terms](https://developer.spotify.com/terms) allow keeping history and old rankings with the person's agreement.
- Match the owner. The previous app only knows Spotify's older `id`. Compare it with the signed-in profile and save under `account_id`. If they differ, import nothing. See [#211](https://github.com/Suzkapu/Analytify/issues/211).
- Make a [backup](../how-to/backup-and-recovery.md) and set the date on which it and the exported files are deleted.
- Compare the counts in the report with the old tables. The report contains no songs or plays.

The maintainer runs the import on real data. The Developer Terms do not allow entering Spotify content into AI-assisted development tools, so tests use invented records.

## Before importing Spotify's own export file

People can request their [extended streaming history](https://support.spotify.com/us/article/understanding-your-data/) from Spotify. It covers the lifetime of the account and says how long each stream was played. Two things are missing before Analytify can read it.

- Its time is when the stream **ended**. A play is recognised by its song and time, so the same play counts twice if the Web API reports another moment. Check that first, then decide how to match the two.
- A play needs optional fields for the listening time and for what its time means.
