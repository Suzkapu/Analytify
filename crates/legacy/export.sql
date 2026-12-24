-- Reads rankings and plays of the previous Analytify. It changes nothing and can run as often as
-- needed while the old collector keeps working.
--
--   psql "$DATABASE" -qAt -v ON_ERROR_STOP=1 -f crates/legacy/export.sql > old.jsonl
--
-- The result contains listening data. Keep it on your own computer and delete it after the import.
-- Genres are left out, because the old tables mix points and percentages in one column.
-- Every line is one JSON object, see `src/row.rs`.

begin transaction isolation level repeatable read read only;

-- One person can have several rows. The verified Spotify ID holds them together, and profiles
-- without one are left out, because nobody knows whose they are.
-- The old day began at 01:00, so today's list can still change.
select jsonb_build_object('row', 'account', 'account', u.verified_spotify_id,
  'today', ((now() at time zone coalesce(s.timezone, 'Europe/Vienna')) - interval '1 hour')::date)
from public.users u left join public.sync_user_settings s on s.user_id = u.id
where u.verified_spotify_id is not null
order by u.verified_spotify_id, u.id;

-- What the old screens showed for a day. A list can be empty.
select jsonb_build_object('row', 'snapshot', 'account', u.verified_spotify_id, 'list', l.list,
  'range', p.range, 'day', p.snapshot_date, 'entries', coalesce(l.entries, '[]'))
from public.stats_snapshots p
join public.users u on u.id = p.user_id and u.verified_spotify_id is not null
cross join lateral (
  select 'songs' as list, jsonb_agg(jsonb_build_array(t.rank, t.track_id) order by t.rank) as entries
  from public.stats_snapshot_tracks t where t.snapshot_id = p.id
  union all
  select 'artists', jsonb_agg(jsonb_build_array(a.rank, a.artist_id) order by a.rank)
  from public.stats_snapshot_artists a where a.snapshot_id = p.id
) l
order by u.verified_spotify_id, p.snapshot_date, p.range, l.list, p.id;

-- The same lists in an older table, often with the real time.
select jsonb_build_object('row', 'history', 'account', u.verified_spotify_id, 'list', h.list,
  'range', h.time_range, 'utc_ms', floor(extract(epoch from h.fetched_at) * 1000)::bigint,
  'offset', (extract(epoch from (h.fetched_at at time zone coalesce(s.timezone, 'Europe/Vienna'))
    - (h.fetched_at at time zone 'UTC')) / 60)::integer,
  'entries', jsonb_agg(jsonb_build_array(h.rank, h.item) order by h.rank))
from (
  select 'songs' as list, user_id, time_range, fetched_at, rank, track_id as item
  from public.user_top_tracks_history
  union all
  select 'artists', user_id, time_range, fetched_at, rank, artist_id
  from public.user_top_artists_history
) h
join public.users u on u.id = h.user_id and u.verified_spotify_id is not null
left join public.sync_user_settings s on s.user_id = u.id
group by u.verified_spotify_id, u.id, h.list, h.time_range, h.fetched_at, s.timezone
order by u.verified_spotify_id, h.fetched_at, h.time_range, h.list, u.id;

select jsonb_build_object('row', 'play', 'account', u.verified_spotify_id, 'song', h.track_id,
  'utc_ms', floor(extract(epoch from h.played_at) * 1000)::bigint,
  'offset', (extract(epoch from (h.played_at at time zone coalesce(s.timezone, 'Europe/Vienna'))
    - (h.played_at at time zone 'UTC')) / 60)::integer)
from public.listening_history h
join public.users u on u.id = h.user_id and u.verified_spotify_id is not null
left join public.sync_user_settings s on s.user_id = u.id
order by u.verified_spotify_id, h.played_at, h.track_id;

select jsonb_build_object('row', 'item', 'item', jsonb_build_object('kind', 'artist', 'id', id,
  'name', name, 'picture', image_url, 'url', spotify_url))
from public.artists order by id;

select jsonb_build_object('row', 'item', 'item', jsonb_build_object('kind', 'album', 'id', b.id,
  'title', b.name, 'released', b.release_date, 'total', b.total_tracks, 'picture', b.image_url,
  'url', b.spotify_url, 'artist', coalesce((
    select min(a.name) from public.album_artists x join public.artists a on a.id = x.artist_id
    where x.album_id = b.id having count(*) = 1), '')))
from public.albums b order by b.id;

select jsonb_build_object('row', 'item', 'item', jsonb_build_object('kind', 'song', 'id', t.id,
  'title', t.name, 'album', t.album_id, 'seconds', t.duration_ms / 1000, 'explicit', t.explicit,
  'url', t.spotify_url, 'isrc', t.isrc, 'artists', coalesce((
    select jsonb_agg(jsonb_build_object('id', a.id, 'name', a.name) order by x.artist_rank)
    from public.track_artists x join public.artists a on a.id = x.artist_id
    where x.track_id = t.id), '[]')))
from public.tracks t order by t.id;

commit;
