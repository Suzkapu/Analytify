#!/usr/bin/env bash
# Copies the data of the Song League once a day. The name of a copy is the day of the week, so
# nothing that was deleted lives longer than a week. ROOT is only for tests.
set -euo pipefail
umask 077

data=${ROOT:-}/var/lib/song-league/data
program=${ROOT:-}/opt/song-league/server
copies=${ROOT:-}/var/backups/song-league
[[ -e "$data" ]] || exit 0
mkdir -p "$copies"
copy=$copies/$(date +%u)
if [[ ! -s "$data" ]]; then
  echo "The file with the data is empty. The older copies stay." >&2
  exit 1
fi
# The server may write meanwhile. It drops a last line that was cut off.
cp "$data" "$copies/unchecked"
# A damaged file must not take the place of a good copy. It stays beside them until the next day.
"$program" check "$copies/unchecked"
mv -f "$copies/unchecked" "$copy"
