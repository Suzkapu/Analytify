#!/usr/bin/env bash
# Takes the export of the previous Analytify from the input. Run it as root on the server. Only one
# program may open the data, so the server pauses for a few seconds. Doing it twice is fine.
set -euo pipefail

systemctl stop analytify-server.service
trap 'systemctl start analytify-server.service' EXIT
runuser -u analytify-server -- bash -c \
  'set -a; . /etc/analytify-server.env; exec /opt/analytify-server/server import -'
