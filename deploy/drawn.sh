#!/usr/bin/env bash
# Fails when less than a share of a picture has a colour. The texts on the screen are found even when
# the page is drawn in the wrong places, so the emulator test looks at some colours too.
# Usage: convert picture.png -crop 400x104+340+168 -depth 8 txt:- | deploy/drawn.sh <r,g,b> <percent>
set -euo pipefail

awk -v color="$1" -v least="$2" '
  function off(a, b) { return a > b ? a - b : b - a }
  BEGIN { split(color, want, ",") }
  /^[0-9]+,[0-9]+:/ {
    all++
    split($0, part, /[(),]/)
    if (off(part[3], want[1]) < 40 && off(part[4], want[2]) < 40 && off(part[5], want[3]) < 40) found++
  }
  END {
    share = all ? 100 * found / all : 0
    printf "%.1f%% have the colour %s, at least %s%% should.\n", share, color, least > "/dev/stderr"
    exit !(all && share >= least)
  }'
