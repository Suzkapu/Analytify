#!/usr/bin/env bash
# Installs the Dioxus command line tool on a GitHub runner.
set -euo pipefail
folder=$RUNNER_TEMP/dx
if [ "${RUNNER_OS:-Linux}" = Windows ]; then
  folder=$(cygpath -u "$folder")
  file=dx-x86_64-pc-windows-msvc.zip
  checksum=$DX_SHA256_WINDOWS
elif [ "$(uname -m)" = aarch64 ]; then
  file=dx-aarch64-unknown-linux-gnu.tar.gz
  checksum=$DX_SHA256_ARM64
else
  file=dx-x86_64-unknown-linux-gnu.tar.gz
  checksum=$DX_SHA256
fi
mkdir -p "$folder"
curl -fsSL --retry 5 --retry-all-errors "https://github.com/DioxusLabs/dioxus/releases/download/v$DX_VERSION/$file" -o "$folder-$file"
echo "$checksum  $folder-$file" | sha256sum --check
case $file in
  # The tar that comes with Windows also opens zip files.
  *.zip) "$SYSTEMROOT/System32/tar.exe" -xf "$(cygpath -w "$folder-$file")" -C "$(cygpath -w "$folder")" ;;
  *) tar -xzf "$folder-$file" -C "$folder" ;;
esac
if [ "${RUNNER_OS:-Linux}" = Windows ]; then
  cygpath -w "$folder" >> "$GITHUB_PATH"
else
  echo "$folder" >> "$GITHUB_PATH"
fi
"$folder/dx" --version
