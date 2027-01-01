#!/usr/bin/env bash
# Builds the unsigned release package for one processor type.
set -euo pipefail
rustup target add "$TARGET"
export ANDROID_NDK_HOME=${ANDROID_NDK_LATEST_HOME:-${ANDROID_NDK_HOME:?}}
sed -i "0,/^version = .*/s//version = \"$VERSION\"/" Cargo.toml
install -D deploy/maven.gradle "${GRADLE_USER_HOME:-$HOME/.gradle}/init.d/maven.gradle"
# dx also makes a debug package on the way. The release package is made from the same project.
bash deploy/when-refused.sh dx build --android --release --package analytify-client --target "$TARGET"

project=$(find target/dx/analytify-client/release/android -maxdepth 2 -name gradlew -printf '%h\n' | head -1)
cp -r apps/client/android/res/. "$project/app/src/main/res/"
# The widget only joins the package that is published, see the manifest there.
mkdir -p "$project/app/src/release"
cp -r apps/client/android/widget/. "$project/app/src/release/"
sed -i "s/versionCode = 1$/versionCode = ${VERSION##*.}/" "$project/app/build.gradle.kts"
grep -E 'version(Code|Name)' "$project/app/build.gradle.kts"
(cd "$project" && chmod +x gradlew && bash "$OLDPWD/deploy/when-refused.sh" ./gradlew --no-daemon assembleRelease)

mkdir -p out
cp "$project/app/build/outputs/apk/release/app-release-unsigned.apk" "out/Analytify-$VERSION-android-${TARGET%%-*}-unsigned.apk"
ls -l out
