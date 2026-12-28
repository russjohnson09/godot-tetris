# Windows Setup Notes

How the Windows dev machine is set up for this repo — Godot, the
Android toolchain, and the emulator test loop for
`godot/board_games_godot3`.

## Godot

- Editor: Godot **3.6.stable** at `C:\Godot_v3.6-stable_win64.exe\`
  (matches `GODOT_VERSION: "3.6"` in
  `.github/workflows/build-board-games-godot3*.yml`).
- `godot3` is on `PATH` via a two-file shim in `~/bin/`:
  - `~/bin/godot3` — bash script: `exec "/c/Godot_v3.6-stable_win64.exe/Godot_v3.6-stable_win64.exe" "$@"`
  - `~/bin/godot3.cmd` — same target for cmd.exe/PowerShell
- Godot 3's Windows build attaches stdout/stderr normally, so
  `--export-debug` output is visible; there is no `_console` variant.
- The `*_godot3` smoke tests default to a `godot3` command for their
  `GODOT3` env var, which the shim name already satisfies.
- Editor settings live in `%APPDATA%\Godot\` (`editor_settings-3.tres`,
  `keystores/`, `templates/`). Android SDK/JDK/keystore paths for
  exports are configured there — `godot3 --export-debug Android`
  works from the command line once the presets are generated
  (`tools/gen_export_presets.sh`).

## Android SDK / emulator

- SDK root: `%LOCALAPPDATA%\Android\Sdk` (Android Studio install).
  Contains `platform-tools` (adb), `emulator`, `build-tools`,
  `platforms`, `ndk/30.0.16248370`, and `system-images`.
- System image: `system-images;android-36;google_apis_playstore;x86_64`
  (API 36 — includes ARM-to-x86 translation, so the arm64-v8a-only
  `board_games_godot3` APK runs on it).
- AVD: `Medium_Phone_API_36.0`.
- `adb` is on `PATH` via the same `~/bin/` shim pattern:
  `~/bin/adb` → `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe`
  (plus `adb.cmd` for cmd.exe/PowerShell).
- `emulator`/`aapt` are **not** on `PATH`; scripts locate them under
  the SDK via `ANDROID_SDK_ROOT` / `ANDROID_HOME` / the
  `%LOCALAPPDATA%\Android\Sdk` default.

## Running the board_games_godot3 APK on the emulator

`scripts/run-android-emulator.sh` does the whole loop — boot the AVD
if needed, wait for `sys.boot_completed`, `adb install -r` (with
uninstall+retry on signature/version-code conflicts), and launch:

```bash
# from the repository root (Git Bash):
./scripts/run-android-emulator.sh
# defaults: godot/board_games_godot3/build/BoardGamesGodot3.apk + first AVD

./scripts/run-android-emulator.sh path/to/app.apk Medium_Phone_API_36.0
```

Manual equivalent:

```bash
SDK="$LOCALAPPDATA/Android/Sdk"
"$SDK/emulator/emulator.exe" -avd Medium_Phone_API_36.0 &
"$SDK/platform-tools/adb.exe" wait-for-device
"$SDK/platform-tools/adb.exe" shell \
  'while [ "$(getprop sys.boot_completed)" != "1" ]; do sleep 2; done'
"$SDK/platform-tools/adb.exe" install -r \
  godot/board_games_godot3/build/BoardGamesGodot3.apk
"$SDK/platform-tools/adb.exe" shell monkey \
  -p com.example.boardgames -c android.intent.category.LAUNCHER 1
```

Logs (now that `adb` is on `PATH`):

```bash
adb -s emulator-5554 logcat
```

When the script boots the emulator itself, emulator stdout/stderr go
to `${TMPDIR}/android-emulator-<avd>.log` rather than the terminal.

## Building the Android APK locally

`cargo-ndk` is installed and needs `ANDROID_NDK_HOME` (the SDK
default is picked up automatically when it is not set explicitly).
The per-crate GDNative Android builds and the APK export are all
driven by `godot/board_games_godot3/Dockerfile`, so the simplest
local path is the same image CI uses — no host SDK/NDK/JDK setup
needed:

```bash
docker build -f godot/board_games_godot3/Dockerfile \
  -t godot-board-games-godot3/android-apk .
docker run --rm -v "$PWD/out:/out" godot-board-games-godot3/android-apk
# -> out/BoardGamesGodot3.apk
```

Package: `com.example.boardgames`, `version/code` defaults to 3 in
the generated `export_presets.cfg` — bump it (or `adb uninstall`
first) to install over an existing copy.

## Gotchas

- The APK is **arm64-v8a only**. x86_64 emulators need an API 30+
  system image for ARM translation; older images fail with
  `INSTALL_FAILED_NO_MATCHING_ABIS`.
- GDNative load failures show in logcat as
  `Can't open dynamic library` + `Error loading GN nativescript`;
  the game then renders nothing.
