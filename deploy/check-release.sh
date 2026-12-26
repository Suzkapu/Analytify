#!/usr/bin/env bash
# Checks the files of a release in the folder $1: every app is there and arrived undamaged.
set -euo pipefail
cd "$1"
missing=0
for kind in .apk -amd64.deb -arm64.deb -x86_64.AppImage -aarch64.AppImage -setup.exe; do
  if ! grep -qE "^[0-9a-f]{64}  Analytify-[^ ]*${kind//./\\.}\$" SHA256SUMS; then
    echo "::error::The release has no file ending with $kind, or its checksum is missing."
    missing=1
  fi
done
sha256sum --check --strict SHA256SUMS
exit "$missing"
