# Windows Setup Notes

How the Windows dev machine is set up for this repo — Godot, the
Android toolchain, and the emulator test loop for `godot/board_games`.

## Godot

- Editor: Godot **4.8.stable** at `C:\Godot_v4.8-stable_win64.exe\`
  (matches `GODOT_VERSION: "4.8"` in
  `.github/workflows/build-board-games.yml`).
- `godot` is on `PATH` via a two-file shim in `~/bin/`:
  - `~/bin/godot` — bash script: `exec "/c/Godot_v4.8-stable_win64.exe/Godot_v4.8-stable_win64_console.exe" "$@"`
  - `~/bin/godot.cmd` — same target for cmd.exe/PowerShell
- The `_console.exe` variant is deliberate: it keeps stdout/stderr
  attached so `--export-debug` / `--import` output is visible.
- Godot **3.6.stable** (for the `godot/*_godot3` GDNative ports) lives at
  `C:\Godot_v3.6-stable_win64.exe\`, exposed as `godot-3` via the same
  two-file shim pattern:
  - `~/bin/godot-3` — bash script: `exec "/c/Godot_v3.6-stable_win64.exe/Godot_v3.6-stable_win64.exe" "$@"`
  - `~/bin/godot-3.cmd` — same target for cmd.exe/PowerShell
- The `*_godot3` smoke tests default to a `godot3` command for their
  `GODOT3` env var; point `GODOT3` at the shim (`GODOT3=godot-3`) or
  rename/alias as desired.
- Editor settings live in `%APPDATA%\Godot\` (`editor_settings-4.8.tres`,
  `keystores/`, `export_templates/`). Android SDK/JDK/keystore paths
  for exports are configured there — `godot --export-debug Android`
  works from the command line with no extra flags.

## Android SDK / emulator

- SDK root: `%LOCALAPPDATA%\Android\Sdk` (Android Studio install).
  Contains `platform-tools` (adb), `emulator`, `build-tools`,
  `platforms`, `ndk/30.0.16248370`, and `system-images`.
- System image: `system-images;android-36;google_apis_playstore;x86_64`
  (API 36 — includes ARM-to-x86 translation, so the arm64-v8a-only
  `board_games` APK runs on it).
- AVD: `Medium_Phone_API_36.0`.
- `adb` is on `PATH` via the same `~/bin/` shim pattern:
  `~/bin/adb` → `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe`
  (plus `adb.cmd` for cmd.exe/PowerShell).
- `emulator`/`aapt` are **not** on `PATH`; scripts locate them under
  the SDK via `ANDROID_SDK_ROOT` / `ANDROID_HOME` / the
  `%LOCALAPPDATA%\Android\Sdk` default.

## Running the board_games APK on the emulator

`scripts/run-android-emulator.sh` does the whole loop — boot the AVD
if needed, wait for `sys.boot_completed`, `adb install -r` (with
uninstall+retry on signature/version-code conflicts), and launch:

```bash
# from the repository root (Git Bash):
./scripts/run-android-emulator.sh
# defaults: godot/board_games/build/android/BoardGames.apk + first AVD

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
  godot/board_games/build/android/BoardGames.apk
"$SDK/platform-tools/adb.exe" shell monkey \
  -p com.example.boardgames -c android.intent.category.LAUNCHER 1
```

Logs (now that `adb` is on `PATH`):

```bash
adb -s emulator-5554 logcat
```

When the script boots the emulator itself, emulator stdout/stderr go
to `${TMPDIR}/android-emulator-<avd>.log` rather than the terminal.

## Building the Android libraries locally

`cargo-ndk` 4.1.2 is installed. It needs `ANDROID_NDK_HOME` (the SDK
default is picked up automatically by `rust/build-all.sh --android`,
which exports it after locating the newest `ndk/*`):

```bash
# all crates, host + Android arm64:
./rust/build-all.sh --android

# or per crate, from inside the crate dir:
cd rust/firebase/auth_godot
ANDROID_NDK_HOME="$LOCALAPPDATA/Android/Sdk/ndk/30.0.16248370" \
  cargo ndk -t arm64-v8a build -p firebase_auth_godot
```

Output lands at `target/aarch64-linux-android/<profile>/lib*.so`
under each crate — exactly where the `.gdextension` `android.*.arm64`
entries point. **Build all Android libs before exporting the APK**;
exporting mid-build packages 0-byte `.so` files (see
`local/android_godot_problems.md`).

Export the APK from `godot/board_games`:

```bash
cd godot/board_games
godot --export-debug Android build/android/BoardGames.apk
```

Package: `com.example.boardgames`, `version/code` 3 in
`export_presets.cfg` — bump it (or `adb uninstall` first) to install
over an existing copy.

## Gotchas

- The APK is **arm64-v8a only**. x86_64 emulators need an API 30+
  system image for ARM translation; older images fail with
  `INSTALL_FAILED_NO_MATCHING_ABIS`.
- GDExtension load failures show in logcat as
  `Can't open dynamic library: ../../rust/...` +
  `Error loading extension`; the game then renders nothing.
- See `local/android_godot_problems.md` for the two defects found and
  fixed while bringing this up (0-byte `.so` packaging race;
  `JNI_GetCreatedJavaVMs` resolution in `firebase_auth_godot`).
