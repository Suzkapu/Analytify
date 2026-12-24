#!/usr/bin/env bash
# Starts the finished package in an emulator: open, read the address of a sign-in, go back.
set -euo pipefail
echo 'KERNEL=="kvm", GROUP="kvm", MODE="0666", OPTIONS+="static_node=kvm"' | sudo tee /etc/udev/rules.d/99-kvm.rules
sudo udevadm control --reload-rules && sudo udevadm trigger --name-match=kvm
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
which convert > /dev/null || { sudo apt-get update -q > /dev/null; sudo apt-get install -y -q imagemagick > /dev/null; }
export ANDROID_USER_HOME=$RUNNER_TEMP/android ANDROID_AVD_HOME=$RUNNER_TEMP/android/avd
mkdir -p "$ANDROID_AVD_HOME"
# The plain image without Google services. Those update themselves after the first start and Android
# then ends every app that used them. From Android 15 on the app also reaches below the system bars.
image="system-images;android-36;default;x86_64"
(yes || true) | sdkmanager "$image" emulator platform-tools > /dev/null
echo no | avdmanager create avd -n try -k "$image" -d pixel_6
df -h /home /mnt | cat
# "swangle_indirect" passes too, but draws parts of a page twice and in the wrong places.
emulator -avd try -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect > emulator.log 2>&1 &
timeout 90 adb wait-for-device || { cat emulator.log; exit 1; }
timeout 300 adb shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 2; done' || { tail -40 emulator.log; exit 1; }

# Signed the same way as a release, with a key that only exists for this test.
KEY=$(openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout - -days 2 -subj /CN=Try 2> /dev/null)
export KEY
bash deploy/sign-android.sh
adb install out/*.apk
# Otherwise the keyboard asks to read the contacts, and that window can cover the app.
adb shell pm grant com.android.inputmethod.latin android.permission.READ_CONTACTS
# The emulator counts as a device with a keyboard of its own and would not show one.
adb shell settings put secure show_ime_with_hard_keyboard 1
# The screen can only be read while nothing moves.
for scale in window_animation_scale transition_animation_scale animator_duration_scale; do
  adb shell settings put global "$scale" 0
done

app=net.dynv6.analytify

# Takes a picture and prints a small copy into the log, so that it can be checked there.
picture() {
  adb exec-out screencap -p > "out/android-$1.png"
  echo "picture $1 $(convert "out/android-$1.png" -resize 270x -quality 60 jpg:- | base64 -w0)"
}
# Checks that a part of a picture has at least some of a colour. All texts can be there while the page
# is drawn in the wrong places. Texts are found a moment before they are drawn, so the picture is
# taken again a few times. A page that stays wrong fails.
drawn() {
  for _ in 1 2 3 4 5; do
    convert "out/android-$1.png" -crop "$2" -depth 8 txt:- | bash deploy/drawn.sh "$3" 3 && return
    sleep 2
    picture "$1"
  done
  echo "The page $1 is not drawn as it should be." >&2
  return 1
}
# Right after its first start Android sometimes says that its own System UI does not respond, and covers
# the app with it. Only that message is answered, at most twice. One about our app fails the test.
wait_for_system() {
  local where
  adb shell cat /sdcard/screen.xml 2> /dev/null | grep -qE 'text="System UI isn.{1,8}t responding"' || return 0
  where=$(adb shell cat /sdcard/screen.xml | tr '>' '\n' | grep -F 'text="Wait"' | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | tail -1 || true)
  if [ -z "$where" ] || [ "$(wc -l < system-ui.log)" -ge 2 ]; then return 0; fi
  echo "Android says that its System UI does not respond." | tee -a system-ui.log >&2
  adb shell input tap $(echo "$where" | tr -c '0-9\n' ' ' | awk '{ print int(($1 + $3) / 2), int(($2 + $4) / 2) }')
}
# Waits until a text is on the screen and prints where it is.
: > system-ui.log
find_text() {
  local missing=0
  for _ in $(seq 12); do
    # Without this a dump that fails would leave the screen before it, with texts that are gone.
    adb shell rm -f /sdcard/screen.xml
    timeout 20 adb shell uiautomator dump /sdcard/screen.xml > /dev/null 2>&1 || true
    if ! adb shell test -s /sdcard/screen.xml; then
      missing=$((missing + 1))
      if [ "$missing" -ge 5 ]; then
        echo "The screen could not be read while looking for: $1" >&2
        return 1
      fi
      sleep 2
      continue
    fi
    missing=0
    wait_for_system
    where=$(adb shell cat /sdcard/screen.xml | tr '>' '\n' | grep -F "$1" | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | tail -1 || true)
    if [ -n "$where" ]; then
      echo "$where" | tr -c '0-9\n' ' ' | awk '{ print int(($1 + $3) / 2), int(($2 + $4) / 2) }'
      return
    fi
    sleep 2
  done
  echo "Not on the screen: $1" >&2
  return 1
}
# Holds a finger on the last text field and chooses Paste in the menu of Android. An empty field has
# no text to look for. The menu is a window of its own, so all windows are read. The keyboard that
# opens at the first touch can close the menu again, so the finger is held up to three times.
paste_into_field() {
  local field where
  for hold in 1 2 3; do
    field=$(find_text 'class="android.widget.EditText"') || return 1
    adb shell input swipe $field $field 1000
    for _ in $(seq 4); do
      timeout 20 adb shell uiautomator dump --windows /sdcard/menu.xml > /dev/null 2>&1 || true
      where=$(adb shell cat /sdcard/menu.xml | tr '>' '\n' | grep -F 'text="Paste"' | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | head -1 || true)
      if [ -n "$where" ]; then
        adb shell input tap $(echo "$where" | tr -c '0-9\n' ' ' | awk '{ print int(($1 + $3) / 2), int(($2 + $4) / 2) }')
        return
      fi
      sleep 1
    done
    echo "No Paste after hold $hold." >&2
  done
  echo "Holding a text field does not offer Paste. The windows show:" >&2
  adb shell cat /sdcard/menu.xml | grep -oE '(text|content-desc)="[^"]+"' | head -60 >&2 || true
  return 1
}
# The keyboard moves the page up instead of covering the field that is being filled.
above_keyboard() {
  local field keyboard
  adb shell uiautomator dump /sdcard/screen.xml > /dev/null
  field=$(adb shell cat /sdcard/screen.xml | tr '>' '\n' | grep -F 'class="android.widget.EditText"' \
    | grep -oE '[0-9]+\]"' | tail -1 | tr -dc '0-9' || true)
  keyboard=$(adb shell dumpsys window | grep -E 'type=ime .*visible=true' \
    | grep -oE 'frame=\[[0-9]+,[0-9]+' | cut -d, -f2 | sort -n | head -1 || true)
  echo "The field ends at ${field:-?} and the keyboard starts at ${keyboard:-?}."
  # Without a real keyboard only the bar with the buttons counts as one, at the lower edge.
  [ -n "$field" ] && [ -n "$keyboard" ] && [ "$keyboard" -lt 2000 ] && [ "$field" -le "$keyboard" ]
}
# Taps every label of the bottom bar. A label below the system bars would leave the app instead.
tap_every_label() {
  local label shown
  while IFS='|' read -r label shown; do
    adb shell input tap $(find_text "$label") < /dev/null
    find_text "$shown" < /dev/null
  done <<< "History|Listening history
Playlists|Night Drive
Friends|Pending request
Stats|Aurora, Slowly
More|Song League"
  adb shell input keyevent BACK
  find_text "Aurora, Slowly"
}
report() {
  picture last
  echo "Texts on the screen:"
  adb shell cat /sdcard/screen.xml | grep -oE '(text|content-desc)="[^"]+"' | head -40 || true
  adb logcat -b events -d | grep wm_relaunch | tail -5 || true
  adb logcat -d | grep -E "$app|FATAL|panicked|chromium|E AndroidRuntime| $(adb shell pidof "$app" || echo none) " | tail -80 | cut -c1-300
}
trap report ERR
open_address() {
  adb shell am start -W -a android.intent.action.VIEW -d "'$1'"
}

aapt2=$(ls "$ANDROID_HOME"/build-tools/3*/aapt2 | sort -V | tail -1)
"$aapt2" dump badging out/*.apk | grep -E "^(package|application-label:)"
"$aapt2" dump badging out/*.apk | grep -Fqx "application-label:'Analytify'"

adb logcat -c
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
sample=$(find_text "Try it with sample data")
picture login

# Text from another app can be pasted. The return address is a text that the app itself copies.
adb shell input tap $(find_text "Connect Spotify")
adb shell input tap $(find_text '="Copy')
find_text "Copied"
# Android covers a corner of the screen for a moment to show what was copied.
sleep 8
paste_into_field
sleep 1
adb shell uiautomator dump /sdcard/screen.xml
picture pasted
# Pasting can close the keyboard.
adb shell input tap $(find_text 'class="android.widget.EditText"')
sleep 3
picture keyboard
above_keyboard
# Once as the address to copy and once in the field for the client ID.
test "$(adb shell cat /sdcard/screen.xml | grep -oF 'text="net.dynv6.analytify:/' | wc -l)" = 2
adb shell am force-stop "$app"
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
sample=$(find_text "Try it with sample data")

# An answer that belongs to no sign-in is refused, whether the app runs or was ended.
open_address 'net.dynv6.analytify://callback?code=x&state=forged'
find_text "Try it with sample data"
adb shell am force-stop "$app"
open_address 'net.dynv6.analytify://callback?code=x&state=forged'
find_text "The sign-in was cancelled"
picture refused

sample=$(find_text "Try it with sample data")
adb shell input tap $sample
find_text "Aurora, Slowly"
picture stats
drawn stats 400x104+340+168 30,215,96 # the logo
drawn stats 224x104+208+1420 102,218,156 # the lower half of the first cover

# A changed setting of the phone reaches the running app and does not restart its window.
running=$(adb shell pidof "$app")
adb shell settings put secure font_weight_adjustment 300
sleep 3
find_text "Aurora, Slowly"
test "$(adb shell pidof "$app")" = "$running"
adb shell settings delete secure font_weight_adjustment

# Back goes one page back, and the choice survives a restart.
adb shell input tap $(find_text "History")
find_text "Paper Moonlight"
picture history
drawn history 400x104+340+168 30,215,96 # the logo
adb shell input keyevent BACK
find_text "Aurora, Slowly"
adb shell am force-stop "$app"
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
find_text "Aurora, Slowly"

# Every label can be reached with three system buttons and with gestures.
for bars in threebutton gestural; do
  adb shell cmd overlay enable-exclusive --category "com.android.internal.systemui.navbar.$bars"
  sleep 4
  find_text "Aurora, Slowly"
  picture "$bars"
  tap_every_label
done
adb shell cmd overlay enable-exclusive --category com.android.internal.systemui.navbar.threebutton
sleep 4
find_text "Aurora, Slowly"

# The search is another kind of field. It only offers to clear a text that has arrived in the app.
paste_into_field
adb shell input tap $(find_text "Clear search")
find_text "Aurora, Slowly"

# Some changes always replace the window, such as new system colours. The app then starts again.
overlay=com.android.internal.display.cutout.emulation.tall
adb shell cmd overlay enable "$overlay"
sleep 4
find_text "Aurora, Slowly"
adb logcat -b events -d | grep -E "wm_relaunch.*$app"
adb shell cmd overlay disable "$overlay"
sleep 4
find_text "Aurora, Slowly"

crashes=$(adb logcat -d | bash deploy/app-crashes.sh "$app")
if [ -n "$crashes" ]; then
  echo "The app crashed: $crashes" >&2
  report
  exit 1
fi
