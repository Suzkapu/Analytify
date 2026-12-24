-- The tables of the previous Analytify, as far as the export reads them, with invented data.
create table users (id uuid primary key, verified_spotify_id varchar(255));
create table sync_user_settings (user_id uuid primary key, timezone text not null);
create table artists (id varchar(255) primary key, name varchar(255) not null, image_url text, spotify_url text);
create table albums (id varchar(255) primary key, name text not null, total_tracks integer not null,
  release_date date, image_url text, spotify_url text);
create table album_artists (album_id varchar(255), artist_id varchar(255));
create table tracks (id varchar(255) primary key, name text not null, album_id varchar(255),
  duration_ms integer not null, explicit boolean not null, spotify_url text, isrc varchar(100));
create table track_artists (track_id varchar(255), artist_id varchar(255), artist_rank integer);
create table listening_history (user_id uuid, track_id varchar(255), played_at timestamptz);
create table stats_snapshots (id uuid primary key, user_id uuid, range varchar(50), snapshot_date date);
create table stats_snapshot_tracks (snapshot_id uuid, track_id varchar(255), rank integer);
create table stats_snapshot_artists (snapshot_id uuid, artist_id varchar(255), rank integer);
create table user_top_tracks_history (user_id uuid, time_range varchar(50), rank integer,
  track_id varchar(255), fetched_at timestamptz);
create table user_top_artists_history (user_id uuid, time_range varchar(50), rank integer,
  artist_id varchar(255), fetched_at timestamptz);

insert into users values
  ('00000000-0000-0000-0000-000000000001', 'me'),
  ('00000000-0000-0000-0000-000000000002', null),
  ('00000000-0000-0000-0000-000000000003', 'you');
insert into sync_user_settings values ('00000000-0000-0000-0000-000000000003', 'Asia/Tokyo');
insert into artists values ('mira', 'Mira "Vale"', null, null), ('tom', E'Tom\nUfer', null, null);
insert into albums values ('n', 'Nordwind', 3, '2024-02-29', null, null), ('m', 'Mix', 2, null, null, null);
insert into album_artists values ('n', 'mira'), ('m', 'mira'), ('m', 'tom');
insert into tracks values ('a', 'Uferlicht', 'n', 200900, true, null, 'XX-X01-26-00001'),
  ('b', 'Halbmond', 'm', 180000, false, null, null);
insert into track_artists values ('a', 'tom', 1), ('a', 'mira', 0);

-- Shown as empty, but the older table still has it. 16:30 UTC is 18:30 in Vienna in summer.
insert into stats_snapshots values
  ('00000000-0000-0000-0000-0000000000a1', '00000000-0000-0000-0000-000000000001', 'short_term', '2026-07-03'),
  ('00000000-0000-0000-0000-0000000000a2', '00000000-0000-0000-0000-000000000001', 'long_term', '2026-01-03'),
  ('00000000-0000-0000-0000-0000000000a3', '00000000-0000-0000-0000-000000000002', 'long_term', '2026-01-03');
insert into stats_snapshot_artists values ('00000000-0000-0000-0000-0000000000a2', 'mira', 1),
  ('00000000-0000-0000-0000-0000000000a3', 'tom', 1);
insert into user_top_tracks_history values
  ('00000000-0000-0000-0000-000000000001', 'short_term', 2, 'b', '2026-07-03 16:30:00.5+00'),
  ('00000000-0000-0000-0000-000000000001', 'short_term', 1, 'a', '2026-07-03 16:30:00.5+00');
-- 01:00 in Vienna in winter is midnight in UTC.
insert into user_top_artists_history values
  ('00000000-0000-0000-0000-000000000001', 'long_term', 1, 'mira', '2026-01-03 00:00:00+00');
insert into listening_history values
  ('00000000-0000-0000-0000-000000000001', 'a', '2026-07-03 22:30:00.123+00'),
  ('00000000-0000-0000-0000-000000000002', 'a', '2026-07-03 22:30:00.123+00'),
  ('00000000-0000-0000-0000-000000000003', 'b', '2026-01-03 22:30:00+00');
