#!/usr/bin/env bash
# Starts the finished package in an emulator: open, read the address of a sign-in, go back.
set -euo pipefail
echo 'KERNEL=="kvm", GROUP="kvm", MODE="0666", OPTIONS+="static_node=kvm"' | sudo tee /etc/udev/rules.d/99-kvm.rules
sudo udevadm control --reload-rules && sudo udevadm trigger --name-match=kvm
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$PATH"
image="system-images;android-34;google_apis;x86_64"
yes | sdkmanager "$image" emulator platform-tools > /dev/null
echo no | avdmanager create avd -n try -k "$image" -d pixel_6
emulator -avd try -no-window -no-audio -no-boot-anim -no-snapshot -gpu swiftshader_indirect > emulator.log 2>&1 &
adb wait-for-device
timeout 300 adb shell 'while [ "$(getprop sys.boot_completed)" != 1 ]; do sleep 2; done'

tools=$(ls -d "$ANDROID_HOME"/build-tools/3* | sort -V | tail -1)
keytool -genkeypair -keystore try.jks -storepass android -alias try -keyalg RSA -validity 2 -dname CN=Try
"$tools/apksigner" sign --ks try.jks --ks-pass pass:android --out try.apk out/*-unsigned.apk
adb install try.apk

app=net.dynv6.analytify
shot() { sleep "$2"; adb exec-out screencap -p > "out/android-$1.png"; adb shell pidof "$app"; }
adb logcat -c
adb shell am start -W -n "$app/dev.dioxus.main.MainActivity"
shot start 25
# An answer nobody asked for must not open anything or stop the app.
adb shell am start -W -a android.intent.action.VIEW -d "'net.dynv6.analytify://callback?code=x&state=forged'"
shot return 5
adb shell am force-stop "$app"
adb shell am start -W -a android.intent.action.VIEW -d "'net.dynv6.analytify://callback?code=x&state=forged'"
shot cold-return 12
adb shell input tap 540 1390
shot tap 6
adb shell input keyevent BACK
shot back 3
adb logcat -d | grep -E 'FATAL|AndroidRuntime|RustStdoutStderr|panicked' | tail -40 || true
! adb logcat -d | grep -E 'FATAL EXCEPTION|panicked at'
