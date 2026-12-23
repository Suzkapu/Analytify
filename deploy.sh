#!/usr/bin/env bash
set -euo pipefail
host=analytify.dynv6.net
target=${TARGET%/}
[[ "$target" =~ ^/[A-Za-z0-9._/-]+$ && "$target" != *..* ]]
[[ "$GITHUB_SHA" =~ ^[0-9a-f]{40}$ ]]
release="$(dirname "$target")/analytify-releases/web-$GITHUB_SHA-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
keys=$(mktemp -d)
trap 'rm -f "$keys/id" "$keys/hosts"; rmdir "$keys"' EXIT
(umask 077; printf '%s\n' "$SSH_KEY" > "$keys/id"; printf '%s\n' "$HOST_KEYS" > "$keys/hosts")
remote=(ssh -i "$keys/id" -o BatchMode=yes -o StrictHostKeyChecking=yes
        -o "UserKnownHostsFile=$keys/hosts" "$DEPLOY_USER@$host")
printf '{"commit":"%s"}\n' "$GITHUB_SHA" > public/version.json
# Deploy only to the existing symlink-based web layout.
previous=$("${remote[@]}" "test -L '$target' && readlink -f '$target'")
[[ "$previous" =~ ^/[A-Za-z0-9._/-]+$ ]]
tar -C public -cf - . | "${remote[@]}" "mkdir '$release' && tar -C '$release' -xf -"
activate() {
  "${remote[@]}" "ln -s '$1' '$target.next' && mv -Tf '$target.next' '$target'"
}
activate "$release"
for attempt in 1 2 3; do
  if curl -fsS --max-time 10 "https://$host/version.json?v=$GITHUB_SHA" | grep -Fq "$GITHUB_SHA" &&
     curl -fsS --max-time 10 "https://$host/callback" | grep -q 'Listening stats'; then
    exit 0
  fi
  sleep 3
done
activate "$previous"
exit 1
