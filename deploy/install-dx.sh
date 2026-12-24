#!/usr/bin/env bash
# Installs the Dioxus command line tool on a GitHub runner.
set -euo pipefail
folder=$RUNNER_TEMP/dx
if [ "${RUNNER_OS:-Linux}" = Windows ]; then
  folder=$(cygpath -u "$folder")
  file=dx-x86_64-pc-windows-msvc.zip
  checksum=$DX_SHA256_WINDOWS
else
  file=dx-x86_64-unknown-linux-gnu.tar.gz
  checksum=$DX_SHA256
fi
mkdir -p "$folder"
curl -fsSL "https://github.com/DioxusLabs/dioxus/releases/download/v$DX_VERSION/$file" -o "$folder-$file"
echo "$checksum  $folder-$file" | sha256sum --check
case $file in
  *.zip) unzip -q "$folder-$file" -d "$folder" ;;
  *) tar -xzf "$folder-$file" -C "$folder" ;;
esac
if [ "${RUNNER_OS:-Linux}" = Windows ]; then
  cygpath -w "$folder" >> "$GITHUB_PATH"
else
  echo "$folder" >> "$GITHUB_PATH"
fi
"$folder/dx" --version
