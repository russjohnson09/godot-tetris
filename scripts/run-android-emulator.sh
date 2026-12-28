#!/usr/bin/env bash
set -euo pipefail

# Boot the Android emulator (if not already running), install an APK,
# and launch its main activity. Used to test Godot Android exports such
# as godot/board_games_godot3/build/BoardGamesGodot3.apk on a local AVD.
#
# Usage:
#   ./scripts/run-android-emulator.sh [apk-path] [avd-name]
#
# Examples:
#   ./scripts/run-android-emulator.sh
#   ./scripts/run-android-emulator.sh godot/board_games_godot3/build/BoardGamesGodot3.apk Medium_Phone_API_36.0
#
# Defaults:
#   apk-path  godot/board_games_godot3/build/BoardGamesGodot3.apk
#   avd-name  $ANDROID_AVD, else the first AVD in ~/.android/avd
#
# SDK resolution order: $ANDROID_SDK_ROOT, $ANDROID_HOME, then the
# Android Studio default (%LOCALAPPDATA%/Android/Sdk on Windows,
# ~/Android/Sdk elsewhere). adb/emulator/aapt are located under it,
# so they do not need to be on PATH.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APK="${1:-$ROOT_DIR/godot/board_games_godot3/build/BoardGamesGodot3.apk}"
AVD_NAME="${2:-${ANDROID_AVD:-}}"
BOOT_TIMEOUT_SECS=180

SDK="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}"
if [[ -z "$SDK" ]]; then
  for candidate in "${LOCALAPPDATA:+$LOCALAPPDATA/Android/Sdk}" \
                   "$HOME/AppData/Local/Android/Sdk" \
                   "$HOME/Android/Sdk"; do
    if [[ -n "$candidate" && -d "$candidate" ]]; then
      SDK="$candidate"
      break
    fi
  done
fi
if [[ -z "$SDK" || ! -d "$SDK" ]]; then
  echo "error: Android SDK not found; set ANDROID_SDK_ROOT" >&2
  exit 1
fi

# Locate tools, tolerating the .exe suffix Git Bash needs on Windows.
find_tool() {
  local path="$1"
  if [[ -x "$path" ]]; then
    echo "$path"
  elif [[ -x "$path.exe" ]]; then
    echo "$path.exe"
  else
    echo "error: $path not found under $SDK" >&2
    exit 1
  fi
}
ADB="$(find_tool "$SDK/platform-tools/adb")"
EMU="$(find_tool "$SDK/emulator/emulator")"

if [[ ! -f "$APK" ]]; then
  echo "error: APK not found: $APK" >&2
  exit 1
fi

# Package name from the APK manifest (needed for install -r and launch).
AAPT=""
for dir in "$SDK"/build-tools/*/; do
  cand="$(find_tool "${dir%/}/aapt" 2>/dev/null || true)"
  [[ -n "$cand" ]] && AAPT="$cand"
done
if [[ -z "$AAPT" ]]; then
  echo "error: aapt not found under $SDK/build-tools" >&2
  exit 1
fi
PKG="$("$AAPT" dump badging "$APK" | sed -n "s/^package: name='\([^']*\)'.*/\1/p" | head -1)"
if [[ -z "$PKG" ]]; then
  echo "error: could not read package name from $APK" >&2
  exit 1
fi
echo "APK: $APK"
echo "Package: $PKG"

# Pick an AVD if none was given.
if [[ -z "$AVD_NAME" ]]; then
  AVD_INI="$(ls "$HOME/.android/avd"/*.ini 2>/dev/null | head -1 || true)"
  if [[ -z "$AVD_INI" ]]; then
    echo "error: no AVDs found in ~/.android/avd; create one in Android Studio Device Manager" >&2
    exit 1
  fi
  AVD_NAME="$(basename "$AVD_INI" .ini)"
fi
echo "AVD: $AVD_NAME"

# Find an already-running emulator, or boot the AVD.
SERIAL="$("$ADB" devices | awk '/^emulator-.*[[:space:]]+device$/{print $1; exit}')"
if [[ -z "$SERIAL" ]]; then
  LOG_FILE="${TMPDIR:-/tmp}/android-emulator-${AVD_NAME}.log"
  echo "No emulator running; starting '$AVD_NAME' (log: $LOG_FILE) ..."
  nohup "$EMU" -avd "$AVD_NAME" >"$LOG_FILE" 2>&1 &
  disown || true

  deadline=$((SECONDS + 60))
  while [[ -z "$SERIAL" ]]; do
    SERIAL="$("$ADB" devices | awk '/^emulator-.*[[:space:]]+device$/{print $1; exit}')"
    if (( SECONDS >= deadline )); then
      echo "error: emulator did not appear in 'adb devices' within 60s; see $LOG_FILE" >&2
      exit 1
    fi
    sleep 2
  done
fi

# Wait for the guest OS to finish booting.
echo "Waiting for $SERIAL to finish booting ..."
deadline=$((SECONDS + BOOT_TIMEOUT_SECS))
until [[ "$("$ADB" -s "$SERIAL" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" == "1" ]]; do
  if (( SECONDS >= deadline )); then
    echo "error: emulator did not finish booting within ${BOOT_TIMEOUT_SECS}s" >&2
    exit 1
  fi
  sleep 3
done

# Install. -r keeps data when the version code allows it; fall back to a
# clean install when the signature/version changed (e.g. a CI artifact
# signed with a different throwaway keystore).
if "$ADB" -s "$SERIAL" install -r "$APK"; then
  :
else
  echo "install -r failed; uninstalling $PKG and retrying ..."
  "$ADB" -s "$SERIAL" uninstall "$PKG" || true
  "$ADB" -s "$SERIAL" install "$APK"
fi

# Launch the app via its launcher activity.
"$ADB" -s "$SERIAL" shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1 >/dev/null
echo "Launched $PKG on $SERIAL"
echo "Logs: $ADB -s $SERIAL logcat"
