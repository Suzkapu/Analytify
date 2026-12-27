#!/usr/bin/env bash
# Puts everything WebKitGTK starts or loads by itself into an unpacked AppImage. The tool that collects
# the libraries only finds what the app itself links to, so without this the app ends at once on a
# system without the same WebKitGTK.
# Usage: deploy/webkit-helpers.sh <folder of the unpacked AppImage>
set -euo pipefail
app=$1
system=/usr/lib/$(uname -m)-linux-gnu
webkit=$system/webkit2gtk-4.1
modules=$system/gio/modules
inside=$app$system

mkdir -p "$inside/webkit2gtk-4.1/injected-bundle" "$inside/gio/modules"
cp "$webkit/injected-bundle/libwebkit2gtkinjectedbundle.so" "$inside/webkit2gtk-4.1/injected-bundle/"
# Encrypted connections, for example for the covers. The second file says what the first is for, so
# that only the process with the connections loads it.
cp "$modules/libgiognutls.so" "$inside/gio/modules/"
echo "libgiognutls.so: gio-tls-backend" > "$inside/gio/modules/giomodule.cache"

for helper in WebKitNetworkProcess WebKitWebProcess; do
  cp "$webkit/$helper" "$inside/webkit2gtk-4.1/$helper.bin"
  # Only these two get the folder with the libraries. The app must not hand it on to the browser of the
  # person, which would then start with the wrong libraries.
  cat > "$inside/webkit2gtk-4.1/$helper" <<'START'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
export LD_LIBRARY_PATH="$here/../.."
exec "$here/$(basename "$0").bin" "$@"
START
  chmod +x "$inside/webkit2gtk-4.1/$helper"
done

# Their libraries, except for those that belong to the system itself, the graphics driver or the fonts.
of_the_system='^(ld-linux.*|lib(c|m|dl|rt|pthread|resolv|util|stdc\+\+|gcc_s|z|GL|EGL|GLX|GLdispatch|OpenGL|GLESv2|gbm|drm|X11|X11-xcb|xcb|fontconfig|freetype|harfbuzz|fribidi|expat|uuid|com_err|gmp|gpg-error|p11-kit|asound|jack|usb-1\.0|wayland-(client|server)))\.so'
ldd "$webkit"/WebKit{Network,Web}Process "$modules/libgiognutls.so" |
  awk '$2 == "=>" && $3 ~ /^\// { print $3 }' | sort -u |
  while read -r library; do
    name=$(basename "$library")
    if [[ ! $name =~ $of_the_system && ! -e $app/usr/lib/$name ]]; then
      cp -L "$library" "$app/usr/lib/$name"
      echo "Added $name"
    fi
  done
# The tool that collects the libraries does not know all of these.
for library in "$app/usr/lib/"*; do
  if [[ $(basename "$library") =~ $of_the_system ]]; then
    rm "$library"
    echo "Left out $(basename "$library")"
  fi
done

# Both libraries look for these files at one fixed place of the system. The new address is as long as
# the old one and starts in the folder that the app is started in.
move() {
  local library=$app/usr/lib/$1 old=$2
  local new=././${old#/usr}
  test "${#old}" = "${#new}"
  grep -qF "$old" "$library"
  sed -i "s|$old|$new|g" "$library"
}
move libwebkit2gtk-4.1.so.0 "$webkit"
move libgio-2.0.so.0 "$modules"

rm "$app/AppRun"
cat > "$app/AppRun" <<'START'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
cd "$here/usr" || exit 1
exec "$here/usr/bin/analytify-client" "$@"
START
chmod +x "$app/AppRun"
