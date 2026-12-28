#!/usr/bin/env bash
# Copies the data of the server once a day. The name of a copy is the day of the week, so
# nothing that was deleted lives longer than a week. ROOT is only for tests.
set -euo pipefail
umask 077

data=${ROOT:-}/var/lib/analytify-server/data
program=${ROOT:-}/opt/analytify-server/server
copies=${ROOT:-}/var/backups/analytify-server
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
