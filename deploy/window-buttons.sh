#!/usr/bin/env bash
# Checks the running Linux app: no title bar around it, and its own button in the top right corner
# closes it. Needs the app on $DISPLAY and ends it.
set -euo pipefail
window=$(xdotool search --name '^Analytify$' | tail -1)
process=$(xdotool getwindowpid "$window")
kill -0 "$process"
# The third number says which decorations the app wants around its window. Zero means none.
hints=$(xprop -id "$window" _MOTIF_WM_HINTS)
echo "$hints"
grep -qE '= 0x[0-9a-f]+, 0x[0-9a-f]+, 0x0,' <<< "$hints" || { echo "The system still draws a title bar." >&2; exit 1; }

eval "$(xdotool getwindowgeometry --shell "$window")"
xdotool mousemove $((X + WIDTH - 26)) $((Y + 26)) click 1
for _ in $(seq 20); do
  # Ended, or only waiting to be cleared away by whoever started it.
  if [[ $(ps -o stat= -p "$process") != [^Z]* ]]; then
    echo "The button closes the app."
    exit 0
  fi
  sleep .5
done
echo "The button in the corner does not close the app." >&2
exit 1
