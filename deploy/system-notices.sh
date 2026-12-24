#!/usr/bin/env bash
# Puts the copyright files of all system libraries inside an unpacked AppImage next to them. The tool
# that collects the libraries only finds a few of these files.
# Usage: deploy/system-notices.sh <folder of the unpacked AppImage>
set -euo pipefail
app=$1
docs=${DOCS:-/usr/share/doc}
mapfile -t libraries < <(find "$app/usr/lib" -name '*.so*' -printf '%f\n' | sort -u)
if [ "${#libraries[@]}" = 0 ]; then
  echo "There are no libraries in $app." >&2
  exit 1
fi
missing=0
for library in "${libraries[@]}"; do
  # The answer looks like "libfoo1:amd64, libfoo1:i386: /usr/lib/x86_64-linux-gnu/libfoo.so.1".
  package=$(dpkg-query -S "*/$library" 2> /dev/null | head -1 | sed 's/[:,].*//' || true)
  if [ -z "$package" ] || [ ! -e "$docs/$package/copyright" ]; then
    echo "No copyright file for $library." >&2
    missing=1
    continue
  fi
  mkdir -p "$app/usr/share/doc/$package"
  cp -L "$docs/$package/copyright" "$app/usr/share/doc/$package/copyright"
done
exit "$missing"
