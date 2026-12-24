#!/usr/bin/env bash
# Prints the lines of an Android log that show a crash of our app: in Java, in native code or in
# Rust. Other programs crash too, such as the tool that reads the screen in the emulator.
# Usage: adb logcat -d | deploy/app-crashes.sh <app>
set -euo pipefail

app=${1//./\\.}
grep -E "AndroidRuntime: Process: $app,|>>> $app <<<|panicked at" || true
