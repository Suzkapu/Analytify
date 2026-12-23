const {createCatalogRepository} = require('./catalog-repository');
const {createHistoryTask} = require('./tasks/history-task');
const {createStatsTask} = require('./tasks/stats-task');
const {createSongLeaguePlaylistsTask} = require('./tasks/song-league-playlists-task');
const {createSharedPlaylistsTask} = require('./tasks/shared-playlists-task');
const {isFridayInTimezone} = require('./date-utils');

const TASK_DEFINITIONS = {
  listening_history: {enabledField: 'history_enabled', intervalField: 'history_interval_minutes', unitField: 'history_interval_unit', defaultUnit: 'minutes'},
  // Only Song League ever made this task required, so the withdrawn game must
  // not keep collecting for people who did not switch it on themselves.
  stats_short_term: {enabledField: 'short_term_enabled', intervalField: 'short_term_interval_hours', unitField: 'short_term_interval_unit', defaultUnit: 'hours'},
  stats_medium_term: {enabledField: 'medium_term_enabled', intervalField: 'medium_term_interval_hours', unitField: 'medium_term_interval_unit', defaultUnit: 'hours'},
  stats_long_term: {enabledField: 'long_term_enabled', intervalField: 'long_term_interval_hours', unitField: 'long_term_interval_unit', defaultUnit: 'hours'},
  song_league_playlists: {
    enabledField: 'song_league_playlists_enabled',
    requiredField: 'song_league_playlists_required',
    fridayOnlyField: 'song_league_playlist_fridays_only',
    intervalField: 'song_league_playlist_interval_minutes',
    unitField: 'song_league_playlist_interval_unit', defaultUnit: 'minutes'
  },
  shared_playlists: {
    enabledField: 'shared_playlists_enabled',
    requiredField: 'shared_playlists_required',
    intervalField: 'shared_playlist_interval_minutes',
    unitField: 'shared_playlist_interval_unit', defaultUnit: 'minutes'
  }
};

const SPOTIFY_RESTRICTED_TASKS = new Set([
  'listening_history', 'stats_short_term', 'stats_medium_term',
  'stats_long_term', 'song_league_playlists'
]);

// Song League is a game built on Spotify Content. The operator withdrew it on
// 23 December 2026, and the approval reference does not bring it back.
const WITHDRAWN_TASKS = new Set(['song_league_playlists']);

function isPolicyApprovedTask(taskKey, approvalReference = '') {
  if (WITHDRAWN_TASKS.has(taskKey)) return false;
  return !SPOTIFY_RESTRICTED_TASKS.has(taskKey) || approvalReference.trim().length > 0;
}

function isScheduledTaskAllowed(taskKey, settings, now = new Date()) {
  const definition = TASK_DEFINITIONS[taskKey];
  if (definition.requiredField && settings[definition.requiredField] === true) return true;
  if (!definition.fridayOnlyField || settings[definition.fridayOnlyField] === false) return true;
  return isFridayInTimezone(now, settings.timezone || 'Europe/Vienna');
}

function intervalMilliseconds(taskKey, settings) {
  const definition = TASK_DEFINITIONS[taskKey];
  const value = Math.max(1, Number(settings[definition.intervalField]) || 1);
  const unit = settings[definition.unitField] || definition.defaultUnit;
  const multiplier = {minutes: 60_000, hours: 3_600_000, days: 86_400_000}[unit];
  if (!multiplier) throw new Error(`Unsupported interval unit: ${unit}`);
  return value * multiplier;
}

function createTaskRegistry(dependencies) {
  const catalog = createCatalogRepository(dependencies.supabase, dependencies.spotify);
  const stats = createStatsTask({...dependencies, catalog});
  return {
    listening_history: createHistoryTask({...dependencies, catalog}),
    stats_short_term: stats,
    stats_medium_term: stats,
    stats_long_term: stats,
    song_league_playlists: createSongLeaguePlaylistsTask(dependencies),
    shared_playlists: createSharedPlaylistsTask(dependencies)
  };
}

module.exports = {TASK_DEFINITIONS, SPOTIFY_RESTRICTED_TASKS, isPolicyApprovedTask, intervalMilliseconds, isScheduledTaskAllowed, createTaskRegistry};
