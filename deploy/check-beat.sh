#!/usr/bin/env bash
# Checks that the app draws as often as a fast screen, also when the graphics driver refuses to tell
# its beat, see crates/platform/src/beat.rs. beat/driver.c plays such a driver, so this needs neither
# the hardware nor a visible window.
# Usage: deploy/check-beat.sh <program>
set -euo pipefail
program=$(realpath "$1")
here=$(cd "$(dirname "$0")" && pwd)
try=$(mktemp -d)
rate=165
seconds=5
started=()
# shellcheck disable=SC2329 # used by the trap
clean() {
  kill "${started[@]}" 2> /dev/null || true
  wait 2> /dev/null || true
  # The desktop's file portal can still have a folder of its own mounted here, as in check-graphics.sh.
  # What stays behind in a temporary folder says nothing about the app, so it does not decide the check.
  rm -rf "$try" 2> /dev/null || true
}
trap clean EXIT

gcc -shared -fPIC -I/usr/include/libdrm -o "$try/driver.so" "$here/beat/driver.c"
export XDG_RUNTIME_DIR=$try XDG_DATA_HOME=$try/data XDG_CONFIG_HOME=$try/config XDG_CACHE_HOME=$try/cache
# WebKitGTK's helpers use X11, the window itself Wayland. The screen is as large in millimetres as it
# is in dots.
Xvfb :78 -screen 0 1300x900x24 > /dev/null 2>&1 &
started+=($!)
weston --backend=headless-backend.so --socket=beat --width=1300 --height=900 --idle-time=0 > "$try/weston.log" 2>&1 &
started+=($!)
sleep 2
DISPLAY=:78 WAYLAND_DISPLAY=beat XDG_SESSION_TYPE=wayland WEBKIT_DISABLE_DMABUF_RENDERER=1 \
  LD_PRELOAD=$try/driver.so SCREEN_ASKED=$try/asked SCREEN_RATE=$rate \
  SCREEN_WIDTH_MM=1303 SCREEN_HEIGHT_MM=898 "$program" > "$try/app.log" 2>&1 &
started+=($!)

count() { stat -c %s "$try/asked" 2> /dev/null || echo 0; }
sleep 8
before=$(count)
sleep $seconds
beats=$((($(count) - before) / seconds))
echo "WebKitGTK follows a screen with $rate pictures a second at $beats a second."
# WebKitGTK's own clock runs at 62. A busy computer misses some pictures, so this only asks for clearly more.
if [ $beats -lt 100 ] || [ $beats -gt $((rate + 5)) ]; then
  tail -n 20 "$try/weston.log" "$try/app.log"
  exit 1
fi
