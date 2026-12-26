#!/usr/bin/env bash
# Adds HTTPS to the Song League with the Certbot of the server, which also renews it. Does nothing
# if it is there already. Run it as root: https.sh league.example
# The logs of the workflow are public, so Certbot's own words stay on the server. ROOT is only for
# tests.
set -euo pipefail

address=$1
site=${ROOT:-}/etc/nginx/sites-available/song-league
if grep -q ssl_certificate "$site"; then
  exit 0
fi
if ! command -v certbot >/dev/null; then
  echo "Certbot is not installed on the server, so HTTPS for $address is missing." >&2
  exit 1
fi
if ! certbot --nginx --domain "$address" --redirect --non-interactive --agree-tos >/dev/null 2>&1; then
  echo "Certbot did not get a certificate for $address. Its log on the server says why." >&2
  exit 1
fi
echo "HTTPS works for $address."
