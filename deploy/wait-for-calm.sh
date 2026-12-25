#!/usr/bin/env bash
# Waits until the connected Android device has finished its own work after a start: at least half of
# its computing time was free twice in a row. Goes on after about 90 seconds in any case.
set -euo pipefail
pause=${PAUSE:-3}
# All time and the free part of it, since the device started.
times() { adb shell cat /proc/stat | awk '$1 == "cpu" { for (i = 2; i <= 9; i++) all += $i; print all, $5 + $6 }'; }
read -r all free < <(times)
calm=0
for look in $(seq 30); do
  sleep "$pause"
  read -r all_now free_now < <(times)
  if [ $(((free_now - free) * 2)) -ge $((all_now - all)) ]; then calm=$((calm + 1)); else calm=0; fi
  if [ "$calm" = 2 ]; then
    echo "Android is calm after $((look * pause)) seconds."
    exit 0
  fi
  all=$all_now free=$free_now
done
echo "::warning::Android is still busy after $((look * pause)) seconds. The test goes on."
