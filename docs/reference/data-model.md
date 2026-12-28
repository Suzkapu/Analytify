# Data model

What a saved ranking or play contains and how data from the previous app becomes one. [How data is kept](../explanation/architecture.md#how-data-is-kept) explains the rules around it. The shapes are in `crates/storage/src/record.rs`, and the code decides if this page differs.

With Spotify, the app saves these records once someone turns on sync or automatic collection.

## Records

Every record belongs to one account at one source. An account is the permanent ID that the source offers for linking accounts. At Spotify that is [`account_id`](https://developer.spotify.com/documentation/web-api/reference/get-current-users-profile).

| Record | Fields |
| --- | --- |
| Ranking | List (songs or artists), period, time, completeness, basis, origin and the IDs from first place to last |
| Play | Song, time, what the time means, how long it was heard if known, the music service if known, and origin |
| Coverage | Start, end and whether that time was recorded or is a gap. Every range is a record of its own, so two open windows never overwrite each other |
| Item | Description of a song, album or artist that a ranking or play refers to |
| Deletion | The removed record and when it was removed. For a play also its details, to recognise it with another time |

- **Time** is the instant in UTC with the local offset at that moment, so travelling does not move old entries to another day. If only the day is known, the record says so.
- **Completeness** is complete, partial or unknown. Only a complete ranking proves that a song was not in it.
- **Basis** says whether the source reported a ranking or Analytify calculated it. The two are never compared with each other.
- **Calculated rankings** count plays, for sources that only know those. A song counts from 30 seconds heard, or from half of it if it is shorter than a minute. Ties go to the latest play. The list is only complete if the whole period was recorded.
- **What the time of a play means** is its start, its end or unknown. Spotify's Web API does not say it.
- **ISRC** names a recording at every source. Spotify calls the field deprecated, so a song can come without it.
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
- Sign in with the same account. The previous app only knows Spotify's older `id`. Its archives say so, and the import compares that `id` with the signed-in profile and saves under `account_id`. If they differ, nothing is imported.
- Make a [backup](../how-to/backup-and-recovery.md) and set the date on which it and the exported files are deleted.
- Compare the counts in the report with the old tables. The report contains no songs or plays.

The maintainer runs the import on real data. The Developer Terms do not allow entering Spotify content into AI-assisted development tools, so tests use invented records.

## One play with two times

Two deliveries can name different times for one play, for example its start and its end.

- The same kind of time is only the same play if it is exactly equal. Two close times are two plays.
- Different kinds are one play if the starts or the ends are at most two seconds apart. The length that was heard gives the missing end. An unknown time can be either.
- Each play matches at most one other, from the oldest to the newest. A song on repeat keeps its number of plays.
- The first record stays and notes the other time, so both are recognised later, also after someone removed the play.
- Two times more than a day apart are never one play. So only that part of the history has to be read.
- Without enough information both stay. A double play can be found later, a lost one cannot.

A pause during a song moves its start away from what the length suggests. Such a play can count twice.

## Before importing Spotify's own export file

People can request their [extended streaming history](https://support.spotify.com/us/article/understanding-your-data/) from Spotify. It covers the lifetime of the account and says how long each stream was played. Its time is when the stream **ended**. The rule above is tested with invented plays only. Compare the counts for a period that both the file and the Web API cover before anyone relies on it.
