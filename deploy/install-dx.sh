#!/usr/bin/env bash
# Installs the Dioxus command line tool on a GitHub runner.
set -euo pipefail
folder=$RUNNER_TEMP/dx
mkdir -p "$folder"
curl -fsSL "https://github.com/DioxusLabs/dioxus/releases/download/v$DX_VERSION/dx-x86_64-unknown-linux-gnu.tar.gz" -o "$folder.tar.gz"
echo "$DX_SHA256  $folder.tar.gz" | sha256sum --check
tar -xzf "$folder.tar.gz" -C "$folder"
echo "$folder" >> "$GITHUB_PATH"
"$folder/dx" --version
