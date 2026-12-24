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
adb shell cmd uimode night no; sleep 3; drawer; pic light
adb shell cmd uimode night yes; sleep 3; drawer; pic night-live
adb shell am force-stop "$launcher"; sleep 4; drawer; pic night-restarted
adb shell cmd uimode night no; sleep 3; drawer; pic light-live
adb shell uiautomator dump /sdcard/d.xml; at=$(adb shell cat /sdcard/d.xml | tr '>' '\n' | grep 'text="Analytify"' | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | head -1 | tr -c '0-9\n' ' ' | awk '{print int(($1+$3)/2), int(($2+$4)/2)-30}'); echo "at $at"
adb shell input draganddrop $at 540 1100 3000; sleep 3; adb shell input keyevent HOME; sleep 2; pic home-light
adb shell content update --uri content://$launcher.grid_control/icon_themed --bind boolean_value:b:true; sleep 5; pic home-themed-light
adb shell cmd uimode night yes; sleep 5; pic home-themed-night
adb shell content update --uri content://$launcher.grid_control/icon_themed --bind boolean_value:b:false; sleep 5; pic home-night
for mode in no yes; do
  adb shell cmd uimode night $mode; sleep 3; adb shell am force-stop $app
  adb shell screenrecord --time-limit 8 /sdcard/s-$mode.mp4 & sleep 2
  adb shell am start -W -n "$app/dev.dioxus.main.MainActivity" -a android.intent.action.MAIN -c android.intent.category.LAUNCHER
  wait %adb 2>/dev/null; sleep 8; adb pull /sdcard/s-$mode.mp4 out/icon-start-night-$mode.mp4
done
ls -l out; exit 0
