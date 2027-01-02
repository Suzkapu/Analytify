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
bash deploy/sign-android.sh --try
adb install out/*.apk
# Otherwise the keyboard asks to read the contacts, and that window can cover the app.
adb shell pm grant com.android.inputmethod.latin android.permission.READ_CONTACTS
# The emulator counts as a device with a keyboard of its own and would not show one.
adb shell settings put secure show_ime_with_hard_keyboard 1
# The screen can only be read while nothing moves.
for scale in window_animation_scale transition_animation_scale animator_duration_scale; do
  adb shell settings put global "$scale" 0
done
bash deploy/wait-for-calm.sh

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
  adb shell cat /data/local/tmp/screen.xml 2> /dev/null | grep -qE 'text="System UI isn.{1,8}t responding"' || return 0
  where=$(adb shell cat /data/local/tmp/screen.xml | tr '>' '\n' | grep -F 'text="Wait"' | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | tail -1 || true)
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
    adb shell rm -f /data/local/tmp/screen.xml
    timeout 20 adb shell uiautomator dump /data/local/tmp/screen.xml > /dev/null 2>&1 || true
    if ! adb shell test -s /data/local/tmp/screen.xml; then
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
    where=$(adb shell cat /data/local/tmp/screen.xml | tr '>' '\n' | grep -F "$1" | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | tail -1 || true)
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
      timeout 20 adb shell uiautomator dump --windows /data/local/tmp/menu.xml > /dev/null 2>&1 || true
      where=$(adb shell cat /data/local/tmp/menu.xml | tr '>' '\n' | grep -F 'text="Paste"' | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | head -1 || true)
      if [ -n "$where" ]; then
        adb shell input tap $(echo "$where" | tr -c '0-9\n' ' ' | awk '{ print int(($1 + $3) / 2), int(($2 + $4) / 2) }')
        return
      fi
      sleep 1
    done
    echo "No Paste after hold $hold." >&2
  done
  echo "Holding a text field does not offer Paste. The windows show:" >&2
  adb shell cat /data/local/tmp/menu.xml | grep -oE '(text|content-desc)="[^"]+"' | head -60 >&2 || true
  return 1
}
# The keyboard moves the page up instead of covering the field that is being filled.
above_keyboard() {
  local field keyboard
  adb shell uiautomator dump /data/local/tmp/screen.xml > /dev/null
  field=$(adb shell cat /data/local/tmp/screen.xml | tr '>' '\n' | grep -F 'class="android.widget.EditText"' \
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
# A page starts at its top, wherever the one before was left, and Back finds that place again.
pages_keep_their_places() {
  local before after heading
  for _ in 1 2 3; do adb shell input swipe 540 1700 540 700 300; done
  # How far a swipe runs on depends on how busy the emulator is, so slow ones finish the way.
  for _ in $(seq 8); do
    sleep 2
    before=$(place_of "Uferlicht")
    [ "$before" -lt 2000 ] && break
    adb shell input swipe 540 1500 540 1100 1500
  done
  adb shell input tap $(find_text "History")
  heading=$(find_text "Listening history" | cut -d' ' -f2)
  sleep 2
  picture top
  adb shell input keyevent BACK
  for _ in $(seq 10); do
    sleep 1
    after=$(place_of "Uferlicht")
    [ "$after" = "$before" ] && break
  done
  picture back
  echo "The heading stands at $heading, the song at $before before and at $after after going back."
  # Between the bar at the top and the one at the bottom.
  [ "$heading" -gt 200 ]
  [ "$heading" -lt 900 ]
  [ "$before" -gt 300 ]
  [ "$before" -lt 2000 ]
  [ $((after - before)) -ge -8 ]
  [ $((after - before)) -le 8 ]
}
# How far down a text stands, or 0 if it is missing.
place_of() {
  adb shell uiautomator dump /data/local/tmp/screen.xml > /dev/null 2>&1 || true
  adb shell cat /data/local/tmp/screen.xml | tr '>' '\n' | grep -F "$1" | grep -oE '\[[0-9-]+,[0-9-]+\]\[[0-9-]+,[0-9-]+\]' \
    | tail -1 | tr -c '0-9\n-' ' ' | awk '{ print int(($2 + $4) / 2); found = 1 } END { if (!found) print 0 }' || true
}
# How far a widget of ours reaches: left, top, right, bottom.
widget_edges() {
  adb shell uiautomator dump /data/local/tmp/screen.xml > /dev/null 2>&1 || true
  adb shell cat /data/local/tmp/screen.xml | tr '>' '\n' | grep -F 'resource-id="android:id/background"' \
    | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | tail -1 | tr -c '0-9\n' ' ' || true
}
# A touch on the widget leads into the app.
app_comes_up() {
  for _ in $(seq 10); do
    sleep 1
    if adb shell dumpsys activity activities | grep ResumedActivity | grep -q "$app"; then return; fi
  done
  echo "The touch on the widget did not open the app: $1" >&2
  return 1
}
# The app asks Android for the widget, the home screen draws it, and it shows more once it is larger.
# Touches change the period and the list without the app.
home_screen_has_a_widget() {
  local left top right bottom edge
  adb shell input tap $(find_text "More")
  adb shell input tap $(find_text 'text="Settings"')
  adb shell input tap $(find_text 'text="Appearance"')
  for _ in $(seq 8); do
    top=$(place_of 'text="Add to home screen"')
    if [ "$top" -gt 300 ] && [ "$top" -lt 2000 ]; then break; fi
    adb shell input swipe 540 1500 540 900 800
    sleep 1
  done
  picture widget-settings
  adb shell input tap $(find_text 'text="Add to home screen"')
  # The button of Android has the same words as ours, in capital letters.
  find_text 'text="ADD TO HOME SCREEN"'
  picture widget-question
  adb shell input tap $(find_text 'text="ADD TO HOME SCREEN"')
  sleep 8 # The app fills the widget after a short pause.
  adb shell input keyevent HOME
  sleep 2
  if [ -z "$(widget_edges)" ]; then adb shell input swipe 900 1000 100 1000 200; fi
  find_text 'text="Aurora, Slowly"'
  picture widget
  read -r left top right bottom <<< "$(widget_edges)"
  adb shell input swipe $(((left + right) / 2)) $(((top + bottom) / 2)) $(((left + right) / 2)) $(((top + bottom) / 2)) 1000
  sleep 1
  picture widget-held
  adb shell input swipe $(((left + right) / 2)) "$bottom" $(((left + right) / 2)) $((bottom + 700)) 1500
  sleep 2
  picture widget-larger
  adb shell input keyevent HOME
  adb shell input tap $(find_text 'text="Aurora, Slowly"')
  app_comes_up "the first place"
  adb shell input keyevent HOME
  # The upper right corner, well away from the words. A finger is rarely more exact.
  find_text '4 weeks, touch for the next period"'
  read -r left top right bottom <<< "$(widget_edges)"
  edge=$top
  adb shell input tap $((right - 15)) $((edge + 15))
  find_text '6 months, touch for the next period"'
  picture widget-period
  # A row of the list, which is a different kind of touch for Android.
  adb shell input tap $(find_text "text=\"2\" resource-id=\"$app:id/widget_rank\"")
  app_comes_up "a row"
  adb shell input keyevent HOME
  find_text 'content-desc="Top songs, touch for the next list"'
  adb shell input tap $((left + 15)) $((top + 15))
  for _ in $(seq 10); do
    sleep 1
    # The same words can also stand lower, over a short list.
    top=$(place_of 'content-desc="Top artists, touch for the next list"')
    bottom=$(place_of '6 months, touch for the next period"')
    if [ "$top" -gt 0 ] && [ $((top - bottom)) -ge -20 ] && [ $((top - bottom)) -le 20 ]; then break; fi
    top=0
  done
  picture widget-list
  if [ "$top" = 0 ]; then
    echo "The touch on the heading did not show the next list." >&2
    return 1
  fi
  # Over the genres to what was played last. That has no period, so its upper right corner belongs to
  # the heading and leads to the songs, not to another period of the genres.
  adb shell input tap $((left + 15)) $((edge + 15))
  sleep 3
  adb shell input tap $((left + 15)) $((edge + 15))
  find_text 'content-desc="Last played, touch for the next list"'
  picture widget-plays
  adb shell input tap $((right - 15)) $((edge + 15))
  find_text '4 weeks, touch for the next period"'
}
report() {
  picture last
  echo "Texts on the screen:"
  adb shell cat /data/local/tmp/screen.xml | grep -oE '(text|content-desc)="[^"]+"' | head -40 || true
  adb shell dumpsys activity activities | grep ResumedActivity || true
  adb logcat -d | grep -iE "AppWidget|AddItemActivity" | tail -30 | cut -c1-300 || true
  adb logcat -b events -d | grep wm_relaunch | tail -5 || true
  adb logcat -d | grep -E "$app|FATAL|panicked|chromium|E AndroidRuntime| $(adb shell pidof "$app" || echo none) " | tail -80 | cut -c1-300
}
# Also when something inside a function fails, which a trap for errors does not notice.
trap '[ $? = 0 ] || report' EXIT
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
adb shell uiautomator dump /data/local/tmp/screen.xml
picture pasted
# Pasting can close the keyboard.
adb shell input tap $(find_text 'class="android.widget.EditText"')
sleep 3
picture keyboard
above_keyboard
# Once as the address to copy and once in the field for the client ID.
test "$(adb shell cat /data/local/tmp/screen.xml | grep -oF 'text="net.dynv6.analytify:/' | wc -l)" = 2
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

# A sign-in that was started several times still gets its answer. The app removes the open sign-in as
# soon as it uses the answer. The client ID and the code are made up, so Spotify then refuses them.
files=/data/data/$app/files
open_sign_in() {
  adb shell su 0 cat "$files/session.json" | grep -oE 'state[\\":]+[A-Za-z0-9_-]{43}' | grep -oE '[A-Za-z0-9_-]{43}$' || true
}
start_sign_in() {
  adb shell input tap $(find_text 'text="Connect Spotify')
  sleep 3
  if ! adb shell dumpsys activity activities | grep -E 'ResumedActivity' | grep -vq "$app"; then
    echo "The browser did not open." >&2
    return 1
  fi
}
answer_sign_in() {
  local state
  state=$(open_sign_in)
  test -n "$state"
  open_address "net.dynv6.analytify://callback?code=x&state=$state"
  for _ in $(seq 10); do
    sleep 2
    if [ -z "$(open_sign_in)" ]; then return; fi
  done
  echo "The app did not use the answer: $1" >&2
  # A touch wakes the app. If the answer is used now, the app was asleep.
  adb shell input tap $(find_text "Legal")
  sleep 3
  if [ -z "$(open_sign_in)" ]; then echo "It used the answer after a touch." >&2; fi
  return 1
}
adb shell am force-stop "$app"
owner=$(adb shell su 0 stat -c %u:%g "$files")
terms=$(grep -rhoE 'AGREEMENT_VERSION: &str = "[^"]+' crates/features/settings/src | cut -d'"' -f2)
echo "{\"spotify.client\":\"0123456789abcdef0123456789abcdef\",\"agreement\":\"$terms x\"}" > settings.json
adb push settings.json /data/local/tmp/settings.json
adb shell su 0 cp /data/local/tmp/settings.json "$files/settings.json"
adb shell su 0 chown "$owner" "$files/settings.json"
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
for _ in 1 2 3 4 5; do
  start_sign_in
  adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
done
# One round could succeed by chance, because an abandoned attempt only takes the answer if it looks first.
for round in 1 2 3 4; do
  start_sign_in
  answer_sign_in "after several attempts, round $round"
done
# Coming back to the app must never leave it asleep. The switches are many, because that takes bad luck.
start_sign_in
for _ in $(seq 40); do
  adb shell "am start -n $app/dev.dioxus.main.MainActivity; sleep 0.4; input keyevent HOME; sleep 0.3" > /dev/null
done
answer_sign_in "after many switches between apps"
picture answered
# Android may end the app while the browser is open. It then starts the app the way it was first opened
# and hands the answer over a moment later.
start_sign_in
for _ in $(seq 10); do
  adb shell am kill "$app"
  sleep 1
  if ! adb shell pidof "$app"; then break; fi
done
if adb shell pidof "$app"; then
  echo "Android did not end the app." >&2
  exit 1
fi
answer_sign_in "after Android ended the app"
find_text 'text="Connect Spotify'
picture ended
adb shell am force-stop "$app"
adb shell su 0 rm "$files/settings.json"
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"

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
pages_keep_their_places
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

home_screen_has_a_widget
adb shell am force-stop "$app"
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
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

# The answer also arrives if Android closed only the window behind the browser, and nothing crashes.
# Android reads this option only when it starts, so its upper part is started again.
adb shell am force-stop "$app"
adb shell su 0 rm "$files/session.json"
adb shell su 0 cp /data/local/tmp/settings.json "$files/settings.json"
adb shell su 0 chown "$owner" "$files/settings.json"
adb shell settings put global always_finish_activities 1
sleep 5 # Settings are written to the disk with a delay.
adb shell su 0 stop
adb shell su 0 setprop sys.boot_completed 0
adb shell su 0 start
timeout 120 adb shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 2; done'
adb shell wm dismiss-keyguard
bash deploy/wait-for-calm.sh
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
find_text 'text="Connect Spotify'
adb logcat -b events -c
start_sign_in
window_closed() {
  # Android closes hidden windows whenever the visible app changes.
  for _ in $(seq 8); do
    adb shell am start -a android.settings.SETTINGS > /dev/null
    sleep 2
    adb shell input keyevent HOME
    sleep 1
    if adb logcat -b events -d | grep -E "wm_destroy_activity.*$app"; then return; fi
  done
  echo "Android did not close the window. The option is $(adb shell settings get global always_finish_activities)." >&2
  return 1
}
window_closed
answer_sign_in "after the window was closed"
find_text 'text="Connect Spotify'
picture reopened

crashes=$(adb logcat -d | bash deploy/app-crashes.sh "$app")
if [ -n "$crashes" ]; then
  echo "The app crashed: $crashes" >&2
  exit 1
fi
