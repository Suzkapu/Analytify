#!/usr/bin/env bash
# Checks that the app draws with the graphics card on Wayland, see crates/platform/src/graphics.rs, and
# that it goes on without after starts that failed. Needs neither a graphics card nor a visible window:
# WebKitGTK takes the same way with Mesa's graphics card made of software.
# Usage: deploy/check-graphics.sh <program>
set -euo pipefail
program=$(realpath "$1")
try=$(mktemp -d)
started=()
# shellcheck disable=SC2329 # used by the trap
clean() {
  kill "${started[@]}" 2> /dev/null || true
  wait 2> /dev/null || true
  # The desktop's file portal can still have a folder of its own mounted here. What stays behind in a
  # temporary folder says nothing about the app, so it does not decide the check.
  rm -rf "$try" 2> /dev/null || true
}
trap clean EXIT
# Dioxus looks for graphics cards here before it turns them off.
[ -e /dev/dri ] || sudo mkdir /dev/dri

export XDG_RUNTIME_DIR=$try XDG_DATA_HOME=$try/data XDG_CONFIG_HOME=$try/config XDG_CACHE_HOME=$try/cache
# WebKitGTK's helpers use X11, the window itself Wayland.
Xvfb :79 -screen 0 1300x900x24 > /dev/null 2>&1 &
started+=($!)
mkdir "$try/data" "$try/config"
weston --backend=headless-backend.so --socket=graphics --width=1300 --height=900 --idle-time=0 > "$try/weston.log" 2>&1 &
started+=($!)
sleep 2

# Starts the app and says how WebKitGTK draws the page: the graphics card has a thread of its own.
look() {
  env DISPLAY=:79 WAYLAND_DISPLAY=graphics XDG_SESSION_TYPE=wayland "$@" "$program" > "$try/app.log" 2>&1 &
  local app=$!
  started+=("$app")
  sleep 10
  local page
  page=$(pgrep -P "$app" WebKitWeb) || { cat "$try/app.log" >&2; echo "no page"; return; }
  if grep -q Compositor "/proc/$page/task/"*/comm; then echo card; else echo processor; fi
  kill "$app"
  wait "$app" 2> /dev/null || true
}
expect() {
  local what=$1 wanted=$2 now
  shift 2
  now=$(look "$@")
  echo "$what: $now"
  [ "$now" = "$wanted" ] || { echo "Expected: $wanted" >&2; exit 1; }
}

expect "First start" card
marks=$(find "$try/data" "$try/config" -name graphics-start)
[ -z "$marks" ] || { echo "The start left its mark behind: $marks" >&2; exit 1; }
expect "Turned off by the person" processor WEBKIT_DISABLE_DMABUF_RENDERER=1

# A driver that fails ends the app before the page has shown. After two such starts it goes without.
for start in 1 2; do
  DISPLAY=:79 WAYLAND_DISPLAY=graphics XDG_SESSION_TYPE=wayland "$program" > /dev/null 2>&1 &
  app=$!
  for _ in $(seq 100); do
    [ "$(find "$try/data" -name graphics-start -exec cut -d' ' -f2 {} +)" = $start ] && break
    sleep 0.05
  done
  kill -9 "$app"
  wait "$app" 2> /dev/null || true
done
expect "After two failed starts" processor
expect "The start after that" processor
