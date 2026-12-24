#!/usr/bin/env bash
# Publishes a finished web build on analytify.dynv6.net and puts the previous version back if the
# new one does not answer. Usage: deploy/web.sh <folder with index.html>
# `deploy/web.sh --back <name>` puts a previous version back, unless someone published since then.
set -euo pipefail

host=analytify.dynv6.net
target=${TARGET%/}
[[ "$target" =~ ^/[A-Za-z0-9._/-]+$ && "$target" != *..* ]]
[[ "$GITHUB_SHA" =~ ^[0-9a-f]{40}$ ]]
releases="$(dirname "$target")/analytify-releases"
own=web-$GITHUB_SHA-$GITHUB_RUN_ID
if [[ "$1" == --back ]]; then
  [[ "$2" =~ ^web-[0-9a-f]{40}-[0-9]+-[0-9]+$ ]]
else
  site=$1
  test -s "$site/index.html"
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
activate() {
  remote "ln -sfnT '$1' '$target.next' && mv -Tf '$target.next' '$target'"
}
fetch() {
  curl -fsS --max-time 10 "https://$host/$1?check=$GITHUB_RUN_ID-$RANDOM"
}

previous=$(remote "test -L '$target' && readlink -f '$target'")
[[ "$previous" =~ ^/[A-Za-z0-9._/-]+$ ]]
if [[ "$1" == --back ]]; then
  [[ "$(basename "$previous")" == "$own"-* ]] ||
    { echo "::error::Another version is online by now. Nothing was changed."; exit 1; }
  remote "test -s '$releases/$2/index.html'"
  activate "$releases/$2"
  echo "The version $2 is back."
  exit 0
fi
echo "Previous version: $(basename "$previous")"
echo "previous=$(basename "$previous")" >> "$GITHUB_OUTPUT"
release="$releases/$own-$GITHUB_RUN_ATTEMPT"

printf '{"commit":"%s"}\n' "$GITHUB_SHA" > "$site/version.json"
tar -C "$site" -cf - . | remote "mkdir '$release' && tar -C '$release' -xf - && chmod -R a+rX '$release'"

remote bash -s < "$(dirname "$0")/allow-wasm.sh"

activate "$release"
wasm=$(cd "$site" && ls assets/*.wasm)
for _ in 1 2 3 4 5; do
  if fetch version.json | grep -Fq "$GITHUB_SHA" &&
     fetch playlists | grep -Fq '<title>Analytify</title>' &&
     fetch "$wasm" | cmp -s - "$site/$wasm" &&
     curl -fsSI --max-time 10 "https://$host/" | grep -i '^content-security-policy:' | grep -Fq "'wasm-unsafe-eval'"; then
    echo "The new version is live."
    exit 0
  fi
  sleep 3
done
activate "$previous"
echo "::error::The live check failed. The previous version is back."
exit 1
