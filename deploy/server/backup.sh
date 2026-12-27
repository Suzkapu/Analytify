#!/usr/bin/env bash
# Copies the data of the server once a day. The name of a copy is the day of the week, so
# nothing that was deleted lives longer than a week. ROOT is only for tests.
set -euo pipefail
umask 077

data=${ROOT:-}/var/lib/analytify-server/data
copies=${ROOT:-}/var/backups/analytify-server
[[ -e "$data" ]] || exit 0
mkdir -p "$copies"
copy=$copies/$(date +%u)
# The server may write meanwhile. It drops a last line that was cut off.
cp "$data" "$copy.next"
mv -f "$copy.next" "$copy"
