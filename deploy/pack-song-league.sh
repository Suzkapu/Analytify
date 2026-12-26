#!/usr/bin/env bash
# Builds everything that a server needs for the Song League into target/song-league.tar.gz.
# Usage: deploy/pack-song-league.sh [target], for example aarch64-unknown-linux-gnu. It has to run
# on a system that is not newer than the server.
set -euo pipefail
cd "$(dirname "$0")/.."

target=${1:-$(rustc -vV | sed -n 's/^host: //p')}
cargo build --release --locked --package analytify-song-league-server --target "$target"
dx build --web --release --locked --package analytify-song-league

package=$(mktemp -d)
trap 'rm -rf "$package"' EXIT
mkdir "$package/song-league"
cp deploy/song-league/* "$package/song-league/"
cp "target/$target/release/analytify-song-league-server" "$package/song-league/server"
cp -R target/dx/analytify-song-league/release/web/public "$package/song-league/site"
tar -C "$package" -czf target/song-league.tar.gz song-league
echo "target/song-league.tar.gz is ready."
