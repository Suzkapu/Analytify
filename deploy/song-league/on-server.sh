#!/usr/bin/env bash
# Runs on the server for the workflow "Song League". Takes the program for this processor,
# installs it and deletes the package.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
trap 'rm -rf "$here"' EXIT
mv "$here/server-$(uname -m)" "$here/server"
sudo -n bash "$here/install.sh" "$1"
sudo -n bash "$here/https.sh" "$1"
