#!/usr/bin/env bash
# Builds the AppImage and the Debian package for the processor of this computer, then starts the
# AppImage once.
set -euo pipefail
processor=$(uname -m)
sed -i "0,/^version = .*/s//version = \"$VERSION\"/" Cargo.toml
APPIMAGE_EXTRACT_AND_RUN=1 bash deploy/when-refused.sh dx bundle --desktop --release --package analytify-client \
  --package-types appimage --package-types deb --out-dir "$PWD/bundle"
find bundle -type f
mkdir -p out
mv "$(find bundle -name '*.AppImage' | head -1)" "out/Analytify-$VERSION-linux-$processor.AppImage"
mv "$(find bundle -name '*.deb' | head -1)" "out/Analytify-$VERSION-linux-$(dpkg --print-architecture).deb"
chmod +x out/*.AppImage

# An AppImage is a small starter followed by a compressed folder. Only the folder is made again.
app=$PWD/out/Analytify-$VERSION-linux-$processor.AppImage
again=$(mktemp -d)
(cd "$again" && "$app" --appimage-extract > /dev/null)
bash deploy/webkit-helpers.sh "$again/squashfs-root"
bash deploy/system-notices.sh "$again/squashfs-root"
# The graphics driver of the computer needs its own, usually newer version of these. With an old one from
# here the driver of AMD and Intel does not load and the window stays empty.
if ls "$again/squashfs-root/usr/lib/" | grep -E '^libwayland-(client|server)'; then
  echo "These libraries belong to the system." >&2
  exit 1
fi
bash deploy/check-beat.sh "$again/squashfs-root/AppRun"
bash deploy/check-graphics.sh "$again/squashfs-root/AppRun"
echo "Copyright files of $(ls "$again/squashfs-root/usr/share/doc" | wc -l) packages"
mksquashfs "$again/squashfs-root" "$again/folder" -root-owned -noappend -no-progress -comp gzip > /dev/null
head -c "$("$app" --appimage-offset)" "$app" > "$again/starter"
cat "$again/starter" "$again/folder" > "$app"
rm -rf "$again"

# The name in the app menu
dpkg-deb --fsys-tarfile out/*.deb | tar -xO --wildcards "*usr/share/applications/*.desktop" | tee app.desktop
grep -qx "Name=Analytify" app.desktop
test "$(dpkg-deb -f out/*.deb Architecture)" = "$(dpkg --print-architecture)"
dpkg-deb -f out/*.deb Depends | grep -q libwebkit2gtk

# People may not have WebKitGTK at all, so the AppImage has to start without the one of this computer.
system=/usr/lib/$processor-linux-gnu
sudo mv "$system/webkit2gtk-4.1" "$system/webkit2gtk-away"
sudo mv "$system/gio/modules" "$system/gio/modules-away"

export DISPLAY=:77 APPIMAGE_EXTRACT_AND_RUN=1 XDG_DATA_HOME=$PWD/try
Xvfb "$DISPLAY" -screen 0 1300x900x24 &
sleep 2
dbus-run-session "out/Analytify-$VERSION-linux-$processor.AppImage" > app.log 2>&1 &
sleep 20
import -window root out/linux-$processor.png
echo "picture linux-$processor $(convert out/linux-$processor.png -resize 650x -quality 60 jpg:- | base64 -w0)"
cat app.log
for part in WebKitNetworkProcess WebKitWebProcess; do
  pgrep -f "$part.bin" > /dev/null || { echo "$part does not run." >&2; exit 1; }
done
xdotool search --name '^Analytify$'
# A window that only shows one colour means the page did not load.
test "$(identify -format %k out/linux-$processor.png)" -gt 50
bash deploy/window-buttons.sh
