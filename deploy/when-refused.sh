#!/usr/bin/env bash
# Runs a build and repeats it only if a server refused one of its downloads. Maven and GitHub do
# that to GitHub's computers now and then. Every other failure ends the build at once.
set -euo pipefail
log=$(mktemp)
trap 'rm -f "$log"' EXIT
for try in 1 2 3 4; do
  code=0
  "$@" 2>&1 | tee "$log" || code=${PIPESTATUS[0]}
  if [ "$code" = 0 ]; then exit 0; fi
  if [ "$try" = 4 ] || ! grep -qE "Received status code (429|5[0-9][0-9]) from server|Failed to download https://" "$log"; then exit "$code"; fi
  echo "A server refused a download. Trying again."
  sleep $((try * ${PAUSE:-45}))
done
