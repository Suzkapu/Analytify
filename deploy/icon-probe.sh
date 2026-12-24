#!/usr/bin/env bash
# Starts the finished package in an emulator: open, read the address of a sign-in, go back.
set -euo pipefail
echo 'KERNEL=="kvm", GROUP="kvm", MODE="0666", OPTIONS+="static_node=kvm"' | sudo tee /etc/udev/rules.d/99-kvm.rules
sudo udevadm control --reload-rules && sudo udevadm trigger --name-match=kvm
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
{ sudo apt-get update -q > /dev/null; sudo apt-get install -y -q imagemagick ffmpeg > /dev/null; }
export ANDROID_USER_HOME=$RUNNER_TEMP/android ANDROID_AVD_HOME=$RUNNER_TEMP/android/avd
mkdir -p "$ANDROID_AVD_HOME"
# The plain image without Google services. Those update themselves after the first start and Android
# then ends every app that used them.
image="system-images;android-34;default;x86_64"
(yes || true) | sdkmanager "$image" emulator platform-tools > /dev/null
echo no | avdmanager create avd -n try -k "$image" -d pixel_6
df -h /home /mnt | cat
# The renderer "swiftshader_indirect" crashed the emulator itself in most starts once the app had
# several blurred areas over moving layers. The crash was always at the same place in the emulator's own
# thread, not in the app. The same app passed 24 of 24 starts with this renderer.
emulator -avd try -no-window -no-audio -no-boot-anim -no-snapshot -gpu swangle_indirect > emulator.log 2>&1 &
timeout 90 adb wait-for-device || { cat emulator.log; exit 1; }
timeout 300 adb shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 2; done' || { tail -40 emulator.log; exit 1; }

# Signed the same way as a release, with a key that only exists for this test.
KEY=$(openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout - -days 2 -subj /CN=Try 2> /dev/null)
export KEY
bash deploy/sign-android.sh
adb install out/*.apk
# Otherwise the keyboard asks to read the contacts, and that window can cover the app.
adb shell pm grant com.android.inputmethod.latin android.permission.READ_CONTACTS
# The screen can only be read while nothing moves.
for scale in window_animation_scale transition_animation_scale animator_duration_scale; do
  adb shell settings put global "$scale" 0
done


app=net.dynv6.analytify
set +e
adb root; sleep 3; adb wait-for-device
pic() { adb exec-out screencap -p > "out/icon-$1.png"; }
drawer() { adb shell input keyevent HOME; sleep 2; adb shell input swipe 540 1900 540 400 200; sleep 3; }
launcher=$(adb shell cmd package resolve-activity --brief -c android.intent.category.HOME -a android.intent.action.MAIN | tail -1 | cut -d/ -f1); echo "launcher $launcher"

show() { echo "picture $1 $(adb exec-out screencap -p | convert - -resize 480x -quality 70 jpg:- | base64 -w0)"; }
adb shell cmd uimode night no; sleep 3; drawer; show light
adb shell cmd uimode night yes; sleep 3; drawer; show night
part=$(adb shell dumpsys package $app | grep -oE "$app/[A-Za-z0-9_.]+" | grep -v MainActivity | sort -u | head -1); echo "part $part"
adb shell dumpsys package $app | grep -oE "$app/[A-Za-z0-9_.]+" | sort -u
adb shell pm disable "$part"; sleep 4; drawer; show night-after-change
adb shell cmd uimode night no; sleep 3; adb shell pm enable "$part"; sleep 4; drawer; show light-after-change
for mode in no yes; do
  adb shell cmd uimode night $mode; sleep 3; adb shell am force-stop $app; adb shell input keyevent HOME; sleep 1
  adb shell screenrecord --time-limit 6 /sdcard/s.mp4 & rec=$!
  sleep 1.5; adb shell am start -n "$app/dev.dioxus.main.MainActivity" -a android.intent.action.MAIN -c android.intent.category.LAUNCHER
  wait $rec; sleep 1; adb pull /sdcard/s.mp4 s.mp4
  ffmpeg -v error -y -i s.mp4 -vf "fps=4,scale=180:-1,tile=8x3" -frames:v 1 s.png; echo "picture start-night-$mode $(convert s.png -quality 70 jpg:- | base64 -w0)"
done
exit 0
