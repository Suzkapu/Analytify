#!/usr/bin/env bash
# Installs or updates the server for sync and collecting next to the website. The workflow "Sync
# server" runs it. Usage: deploy/server.sh <folder of the package>
# `deploy/server.sh --import <file>` hands the export of the previous Analytify over instead.
# The log is public. Print no addresses of computers, paths or user names.
set -euo pipefail

host=analytify.dynv6.net
keys=$(mktemp -d)
trap 'rm -rf "$keys"' EXIT
(umask 077
 printf '%s\n' "$SSH_KEY" | tr -d '\r' > "$keys/id"
 printf '%s\n' "$HOST_KEYS" | tr -d '\r' > "$keys/hosts")
remote() {
  ssh -i "$keys/id" -o BatchMode=yes -o StrictHostKeyChecking=yes \
    -o "UserKnownHostsFile=$keys/hosts" -o ConnectTimeout=20 "$DEPLOY_USER@$host" "$@"
}
if [[ "$1" == --import ]]; then
  remote "sudo -n /opt/analytify-server/import.sh" < "$2"
  exit
fi
tar -C "$1" -cf - . |
  remote "folder=\$(mktemp -d) && tar -C \"\$folder\" -xf - && bash \"\$folder/on-server.sh\""

for _ in 1 2 3 4 5; do
  # Whoever is not signed in gets exactly this from the server and from nothing else.
  if curl -sS --max-time 10 "https://$host/api/v1/status" 2>/dev/null | grep -Fq '"signed-out"'; then
    echo "The server answers at https://$host/api"
    exit 0
  fi
  sleep 3
done
echo "::error::The server does not answer at https://$host/api"
exit 1
