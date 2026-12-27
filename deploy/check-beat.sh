#!/usr/bin/env bash
# Checks that WebKitGTK asks the app for the beat of the screen, see crates/platform/src/beat.rs.
# Without a display the app ends by itself, right after its libraries were connected.
# Usage: deploy/check-beat.sh <program>
set -euo pipefail
log=$(mktemp)
env -u DISPLAY -u WAYLAND_DISPLAY LD_BIND_NOW=1 LD_DEBUG=bindings timeout 30 "$1" > "$log" 2>&1 || true
found=$(grep -E 'binding file [^ ]*libwebkit2gtk[^ ]* .*`drmWaitVBlank'"'" "$log" || true)
rm "$log"
echo "${found:-WebKitGTK does not ask for the beat of the screen at all.}"
grep -qE 'to [^ ]*analytify-client \[' <<< "$found"
