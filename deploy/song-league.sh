#!/usr/bin/env bash
# Installs or updates the Song League on the server of the website. The workflow "Song League" runs
# it. Usage: deploy/song-league.sh <folder of the package>, with the web address in ADDRESS.
# The log is public. Print no addresses of computers, paths or user names.
set -euo pipefail

host=analytify.dynv6.net
package=$1
if [[ ! "$ADDRESS" =~ ^[a-z0-9-]+(\.[a-z0-9-]+)+$ || "$ADDRESS" == "$host" ]]; then
  echo "::error::Name an address of its own without https://, for example league.example"
  exit 1
fi
leads_to() {
  getent ahostsv4 "$1" | cut -d ' ' -f 1 | sort -u
}
wanted=$(leads_to "$host" || true)
if [[ -z "$wanted" || "$(leads_to "$ADDRESS" || true)" != "$wanted" ]]; then
  echo "::error::$ADDRESS does not lead to the server of the website yet. Nothing was changed."
  exit 1
fi

keys=$(mktemp -d)
trap 'rm -rf "$keys"' EXIT
(umask 077
 printf '%s\n' "$SSH_KEY" | tr -d '\r' > "$keys/id"
 printf '%s\n' "$HOST_KEYS" | tr -d '\r' > "$keys/hosts")
remote() {
  ssh -i "$keys/id" -o BatchMode=yes -o StrictHostKeyChecking=yes \
    -o "UserKnownHostsFile=$keys/hosts" -o ConnectTimeout=20 "$DEPLOY_USER@$host" "$@"
}
tar -C "$package" -cf - . |
  remote "folder=\$(mktemp -d) && tar -C \"\$folder\" -xf - && bash \"\$folder/on-server.sh\" '$ADDRESS'"

for _ in 1 2 3 4 5; do
  # Whoever is not signed in gets exactly this from the league and from nothing else.
  if curl -sS --max-time 10 "https://$ADDRESS/api/v1/me" 2>/dev/null | grep -Fq '"signed-out"'; then
    echo "The Song League answers at https://$ADDRESS"
    exit 0
  fi
  sleep 3
done
echo "::error::The Song League does not answer at https://$ADDRESS"
exit 1
