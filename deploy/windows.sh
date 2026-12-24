#!/usr/bin/env bash
# Builds the installer for Windows, then installs, uses and removes the app.
set -euo pipefail
sed -i "0,/^version = .*/s//version = \"$VERSION\"/" Cargo.toml
bash deploy/when-refused.sh dx bundle --desktop --release --package analytify-client --package-types nsis --out-dir "$PWD/bundle" 2>&1 | tee dx.log
if grep -F "Application may not have an icon" dx.log; then
  exit 1
fi
find bundle -type f
mkdir -p out
mv "$(find bundle -name '*setup.exe' | head -1)" "out/Analytify-$VERSION-windows-x86_64-setup.exe"
powershell -NoProfile -ExecutionPolicy Bypass -File deploy/try-windows.ps1 "out/Analytify-$VERSION-windows-x86_64-setup.exe"
