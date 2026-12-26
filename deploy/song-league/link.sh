#!/usr/bin/env bash
# Prints an invitation for the owner of the Song League. Only one program may open the data, so the
# server stops for a moment. Run it as root. ROOT is only for tests.
set -euo pipefail

settings=${ROOT:-}/etc/song-league.env
trap 'systemctl start song-league.service' EXIT
systemctl stop song-league.service
runuser -u song-league -- bash -c 'set -a; . "$1"; exec /opt/song-league/server link' - "$settings"
