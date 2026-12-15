# Example workflows

Sample GitHub Actions workflows that are **not active**: files here do
nothing until copied into `.github/workflows/`.

| File | What it does |
|---|---|
| `example-opencode.yml` | Runs OpenCode as a GitHub bot on manual dispatch |
| `build-godot-openrouter-chat-android.yml` | Builds the `godot/openrouter_chat` GDExtension for Android arm64, builds the Godot APK, and uploads both the library and the APK as artifacts |
| `build-godot-checkers-android.yml` | Builds the debug Android APK for `godot/checkers` in Docker (`godot/checkers/Dockerfile`) and uploads `Checkers.apk` as an artifact |
| `capture-godot-checkers-mobile-screenshots.yml` | On demand (`workflow_dispatch` only), captures the `godot/checkers` mobile-size screenshots with `godot/checkers/tools/capture-mobile-screenshots.sh`, uploads them as the `godot-checkers-mobile-screenshots` artifact, and posts the artifact link to Slack (the PNGs are not committed; `godot/checkers/screenshots/` is git-ignored) |
| `opencode-implement-checkers-apk.yml` | Runs the OpenCode implement workflow (`.github/workflows/opencode-implement.yml` verbatim; the Java/Android/Godot APK toolchain is installed natively ahead of the implement step, with no Docker) and, on success, builds the `godot/checkers` APK natively from the just-implemented tree, uploads it as an artifact, and posts it (zipped) to Slack |

## `build-godot-openrouter-chat-android.yml`

Builds the Android version of the Rust GDExtension used by
`godot/openrouter_chat` (crate `openrouter_chat_godot` in the
`rust/openrouter_chat` workspace) for **arm64-v8a**
(`aarch64-linux-android`) — the only Android ABI declared in
`godot/openrouter_chat/OpenRouterChatGodot.gdextension`
(`android.debug.arm64` / `android.release.arm64`). The setup follows
`.github/workflows/build-extensions.yml`, which builds the Tetris
extension for Android the same way: Android SDK/NDK 27.2.12479018 via
`sdkmanager`, then `cargo ndk -t arm64-v8a build`
([cargo-ndk](https://github.com/bbqsrc/cargo-ndk)).

### Usage

1. Copy the file, keeping the name, into the live workflows directory:

   ```bash
   cp example_workflows/build-godot-openrouter-chat-android.yml .github/workflows/
   ```

2. Run it manually — Actions tab → “Build godot/openrouter_chat (Android
   arm64) example” → **Run workflow**, or:

   ```bash
   gh workflow run build-godot-openrouter-chat-android.yml -f profile=release
   ```

   The `profile` input (`release` by default, or `debug`) selects the
   Cargo profile, matching the `android.release.arm64` /
   `android.debug.arm64` `.gdextension` entries.

3. Download the `godot/openrouter_chat-android-arm64-<profile>` artifact
   from the run and unzip it at the repository root. The workflow stages
   the library at the exact path the `.gdextension` file declares (both
   `android.debug.arm64` and `android.release.arm64` point at
   `res://../rust/openrouter_chat/target/debug/libopenrouter_chat_godot.so`),
   so the unzip restores:

   ```
   rust/openrouter_chat/target/debug/libopenrouter_chat_godot.so
   ```

   The run also produces the `godot/openrouter_chat-android-apk`
   artifact containing the built APK,
   `godot/openrouter_chat/build/godot/openrouter_chat.apk` (the
   `GODOT_PROJECT_DIR`/`ANDROID_APK_NAME` env vars in the workflow).

4. Open `godot/openrouter_chat` in Godot as usual; the Android library
   is picked up from that path when exporting/running on Android.

### Notes and limitations

- **APK artifact, with prerequisites installed by the workflow.** The
  workflow builds the APK with the Godot client (`godot --headless
  --export-debug/--export-release Android build/godot/openrouter_chat.apk`,
  run in `godot/openrouter_chat`) and uploads it as the
  `godot/openrouter_chat-android-apk` artifact
  (`if-no-files-found: error`, like the library upload). The `Android`
  preset exists in `godot/openrouter_chat/export_presets.cfg`. For
  everything else it installs, in-job: the official **non-mono** Godot
  editor (`GODOT_VERSION`, 4.7.2 — deliberately not the snap, whose
  `4.7.2.stable.mono` templates under `~/snap/...` were never installed;
  see `ANDROID_BUILD_ERRORS.MD`) plus its Android export templates in
  `~/.local/share/godot/export_templates/4.7.2.stable/`, OpenJDK 17 via
  `setup-java`, and `platform-tools` / `build-tools;35.0.1` /
  `platforms;android-35` via `sdkmanager` (per
  [Godot's Android export docs](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html)).
  It then writes the Godot editor settings
  (`~/.config/godot/editor_settings-4.7.tres`:
  `export/android/java_sdk_path`, `export/android/android_sdk_path`,
  `export/android/debug_keystore`, `export/android/shutdown_adb_on_exit=false`)
  and generates a throwaway debug keystore. The release profile reuses
  that throwaway keystore via the `GODOT_ANDROID_KEYSTORE_RELEASE_*`
  env vars; supply a real release keystore via secrets before
  distributing a release APK.
- **Host library for the editor scan.** The workflow first builds the
  Linux x86_64 extension and runs `godot --headless --import`, because
  the editor on the runner resolves `linux.debug.x86_64` — the same
  `target/debug/libopenrouter_chat_godot.so` path the Android library
  is later staged at — and otherwise fails its first scan with
  “Can't open dynamic library”. During the export itself the staged
  file is the aarch64 Android library, which the x86_64 editor cannot
  load, so that message can still appear in the export log; it is
  non-fatal (Godot continues, embeds the Android library, and exits 0).
- **TLS is rustls, not OpenSSL.** `reqwest` is configured with
  `default-features = false` and the `rustls-tls-webpki-roots` feature in
  `rust/openrouter_chat/core/Cargo.toml` and
  `rust/openrouter_chat/openrouter_chat_godot/Cargo.toml`, so the Android
  build needs no prebuilt OpenSSL for Android (see the “Building” section
  of `godot/openrouter_chat/SECURE_KEY_STORAGE.MD`).
- **Secure key storage on Android** uses the Android Keystore-backed
  store from `openrouter_chat_core::secret_store`, which needs the host
  app to have initialized `ndk-context`; otherwise storage calls return
  an error and the app falls back to environment variables. See
  `godot/openrouter_chat/SECURE_KEY_STORAGE.MD`.
- To also build other ABIs (e.g. x86_64 for emulators), add matching
  `android.*.x86_64` entries to the `.gdextension` file and a
  `cargo ndk -t x86_64` build to the workflow.

## `build-godot-checkers-android.yml`

Builds the debug Android APK for `godot/checkers` (arm64-v8a) by
running the project's own `godot/checkers/Dockerfile` in Docker and
uploading the APK as the `godot-checkers-android-apk-debug` artifact.
It is `workflow_dispatch` only and takes **no inputs** — every run
builds the debug version.

### Usage

1. Copy the file, keeping the name, into the live workflows directory:

   ```bash
   cp example_workflows/build-godot-checkers-android.yml .github/workflows/
   ```

2. Run it manually — Actions tab → “Build godot/checkers (Android APK,
   Docker) example” → **Run workflow**, or:

   ```bash
   gh workflow run build-godot-checkers-android.yml
   ```

3. Download the `godot-checkers-android-apk-debug` artifact from the
   run; it contains `Checkers.apk` (`out/Checkers.apk` in the job).
   Install it with `adb install Checkers.apk`.

### Notes and limitations

- **Docker instead of native runner setup.** Unlike the two examples
  above, this workflow installs nothing on the runner itself: it runs
  `docker build -f godot/checkers/Dockerfile --build-arg
  CARGO_PROFILE=debug -t godot-checkers/android-apk .` followed by
  `docker run --rm -v "$PWD/out:/out" godot-checkers/android-apk` —
  exactly the local build documented in `godot/checkers/Dockerfile`
  and the “Android APK (Docker)” section of `godot/checkers/README.md`.
  The Dockerfile is thus the single source of truth for the pinned
  Godot/NDK/Android SDK versions and the Xvfb import/export steps, and
  only Docker (preinstalled on `ubuntu-latest`) is needed on the
  runner. The trade-off is speed: the image is built from scratch on
  every run (SDK/NDK downloads, `cargo install cargo-ndk`, host +
  Android Rust builds), so the job allows 120 minutes rather than the
  60 of the native examples. The build context must stay the
  repository root so the image can lay sources out as
  `/workspace/rust/...` + `/workspace/godot/checkers/`, which the
  `.gdextension`'s `res://../../rust/...` paths require.
- **Debug only, arm64-v8a only.** `CARGO_PROFILE=debug` selects the
  `android.debug.arm64` entry in `CheckersGodot.gdextension` and
  Godot's `--export-debug` for the `Android` preset in
  `godot/checkers/export_presets.cfg` (the only ABI that preset and
  the `.gdextension` declare).
- **Throwaway signing key.** As in the Dockerfile, the APK is signed
  with a debug keystore generated inside the image; supply a real
  release keystore before distributing a release APK.

## `capture-godot-checkers-mobile-screenshots.yml`

Captures the `godot/checkers` mobile screenshots on demand and
publishes them as a workflow artifact instead of committing the
PNGs (the `screenshots/` directory under `godot/checkers/` is
git-ignored). It is `workflow_dispatch` only and takes **no
inputs** — every run captures the script's default pair
(1080x2400 portrait, 2400x1080 landscape).

### Usage

1. Copy the file, keeping the name, into the live workflows
   directory:

   ```bash
   cp example_workflows/capture-godot-checkers-mobile-screenshots.yml .github/workflows/
   ```

2. Run it manually — Actions tab → “Capture godot/checkers
   mobile screenshots example” → **Run workflow**, or:

   ```bash
   gh workflow run capture-godot-checkers-mobile-screenshots.yml
   ```

3. Download the `godot-checkers-mobile-screenshots` artifact
   from the run and unzip it; inside are `mobile-1080x2400/` and
   `mobile-2400x1080/` with the portrait/landscape PNGs. A link
   to that artifact is also posted to the implement workflow's
   Slack channel (`G4NKS3G3D`).

### Notes and limitations

- **Runs the local capture script verbatim.**
  `godot/checkers/tools/capture-mobile-screenshots.sh` builds
  the `checkers_godot` extension, imports the project under
  Xvfb, drives `tools/capture_mobile_screenshots.tscn` at each
  size, and verifies every PNG's dimensions — the workflow only
  supplies what the script needs on a bare runner (Rust, the
  official non-mono Godot 4.7.2 editor — the same version the
  Dockerfile and the other Checkers workflows pin, but no export
  templates, since nothing is exported — Xvfb/`file`, the C
  toolchain, and the X11/Wayland/GL runtime libraries Godot
  dlopens under Xvfb, mirroring `godot/checkers/Dockerfile`).
  See “Mobile screenshots” in `godot/checkers/README.md` for the
  shot list and review checklist.
- **Slack link.** The “Post artifact link to Slack” step runs
  `./scripts/send-slack-message` with the same
  `SLACK_CHANNEL_ID` (`G4NKS3G3D`) as the implement workflow and
  the `SLACK_BOT_TOKEN` repository secret, posting the upload
  step's `artifact-url` output — with the workflow run URL as a
  fallback if that output is ever empty (the artifact is
  downloadable from the run page either way). Without the secret
  the step fails, after the artifact upload has already
  succeeded.
- **Nothing is committed.** The capture writes into
  `godot/checkers/screenshots/mobile-<size>/`, which is ignored
  by git, so runs never dirty the tree; the previously committed
  PNGs were deleted when this workflow was added.

## `opencode-implement-checkers-apk.yml`

`.github/workflows/opencode-implement.yml` copied verbatim
(same `feat/**` push triggers on `BOT_TASKS.MD`/implement
plumbing, permissions, setup steps and "Run OpenCode implement"
step/env), with the Java environment and every APK build
dependency installed natively **ahead of** that step, and the
APK build/export steps appended **after** it. There is no Docker
in this workflow. The only changes to the copied part are the
workflow display name and the env block (`GODOT_VERSION`,
`ANDROID_TARGET`/`ANDROID_ABI`, `NDK_VERSION`,
`ANDROID_BUILD_TOOLS_VERSION`, `ANDROID_PLATFORM_VERSION`,
`APK_NAME`, `OUT_DIR` — the same pinned values as the native
examples and the `godot/checkers/Dockerfile` defaults).

The steps inserted ahead of "Run OpenCode implement", in order
(mirroring `build-godot-openrouter-chat-android.yml` /
`build-secure-password-store-android.yml`):

1. **Install Java 17** — `actions/setup-java@v4`
   (temurin 17): Godot's Android export requires a Java SDK and
   `sdkmanager` needs a JDK; the Godot docs recommend OpenJDK 17.
2. **Install Godot editor and export templates for APK
   export** — official non-mono Godot 4.7.2 + its Android
   templates (plus `xvfb`). The binary is installed as
   `godot-apk` under `~/.local/bin` and invoked by absolute path
   later, deliberately not as `godot`/`godot-4` on PATH, so it
   cannot shadow the snap `godot-4` (mono) the implement agent
   uses; the snap build is not used for export either way.
3. **Add Android Rust target** — `rustup target add
   aarch64-linux-android` for `cargo ndk`.
4. **Install Android SDK** — `android-actions/setup-android@v4`.
5. **Install NDK and cargo-ndk** — explicit
   `sdkmanager "platform-tools" "build-tools;35.0.1"
   "platforms;android-35" "ndk;27.2.12479018"` (setup-android
   alone does not guarantee the versions Godot's export
   validates), `ANDROID_NDK_HOME` exported for later steps, and
   `cargo install cargo-ndk --locked`.
6. **Configure Godot editor Android settings** — throwaway debug
   keystore generated in-job, user editor settings
   (`java_sdk_path`, `android_sdk_path`, `debug_keystore`,
   `shutdown_adb_on_exit=false`, `adb start-server`), exactly
   as in the native examples / Dockerfile.

Installing them ahead of the implement step means toolchain
problems fail fast (before the long implement run) and the
install does not depend on the working tree that step rewrites;
the added env (`JAVA_HOME`, `ANDROID_*`) and tools are harmless
to the implement step itself.

The appended steps, in order:

1. **Build host extension (debug)** — gated on `if: success()`,
   so it only runs when the implement step succeeded.
   `cargo build --manifest-path
   rust/checkers/checkers_godot/Cargo.toml -p checkers_godot`,
   so the editor's import scan finds the `linux.debug.x86_64`
   library.
2. **Import godot/checkers project** — `godot-apk` under Xvfb
   (opengl3 + Dummy audio, not `--headless`), mirroring the
   Dockerfile recipe.
3. **Build Android arm64 extension (debug)** — from inside
   `rust/checkers/checkers_godot`, `cargo ndk -t arm64-v8a build
   -p checkers_godot`; asserts the library landed at the
   `android.debug.arm64` path the `.gdextension` declares (`target/aarch64-linux-android/debug/libcheckers_godot.so`),
   so no staging copy is needed.
4. **Build APK with Godot editor (debug)** — from inside
   `godot/checkers`, Xvfb `godot-apk … --export-debug Android
   build/Checkers.apk`, signed with the in-job throwaway
   keystore (`GODOT_ANDROID_KEYSTORE_DEBUG_*` set in-step, as in
   the native examples).
5. **Stage APK for upload** — copy to `out/Checkers.apk`.
6. **Upload Android APK** — `godot-checkers-android-apk-debug`
   artifact containing the raw `out/Checkers.apk`.
7. **Zip APK for Slack upload** — `out/Checkers.zip` with the
   APK at the archive root (python3 stdlib `zipfile`).
8. **Upload APK to Slack** — `./scripts/send-slack-file`
   (title + comment explaining the zip) with the same
   `SLACK_CHANNEL_ID`/`SLACK_BOT_TOKEN` env as the implement
   step.
9. **Summary** — run-summary note.

Notes and limitations:

- **Builds the just-implemented code.** The native build uses
  the working tree as the implement step left it (its commits
  are already in the local checkout). There is deliberately no
  second `actions/checkout`: it would resolve the triggering
  `GITHUB_SHA` and miss the commits the implement run pushed
  mid-job.
- **Pinned versions are now duplicated.** Dropping the
  Dockerfile removed the single source of truth: the
  Godot/NDK/build-tools/platform pins in this file's env block
  must be kept in sync with `godot/checkers/Dockerfile` and the
  native examples by hand. (The standalone
  `build-godot-checkers-android.yml` still builds that
  Dockerfile; only this implement+APK workflow is Docker-free.)
- **Slack needs the zip.** `send-slack-file` (script-tools)
  accepts only image/video/zip/text uploads
  (`rust/script-tools/src/file.rs`); a raw `.apk` fails its
  extension check before any upload. Hence steps 7/8 above —
  the artifact stays the raw APK. (This change also makes
  `scripts/send-slack-file` executable in git, like
  `scripts/send-slack-message`, so the literal
  `./scripts/send-slack-file` invocation works.)
  Plain `.txt` is accepted (see the `hello.txt` verification
  in `rust/script-tools/README.md`).
- **Shared 360-minute job budget.** One job, the starter's
  timeout (the GitHub-hosted maximum): the SDK/NDK download +
  `cargo install cargo-ndk` ahead of the implement step and the
  host/Android/export builds after it all share that budget, so
  a very long implement run can still starve the APK build. For
  an on-demand APK-only build use
  `build-godot-checkers-android.yml` instead.
- **Debug, arm64-v8a, throwaway key** — as in the Dockerfile
  and `build-godot-checkers-android.yml` above.
- **Verified the native sequence locally** end-to-end (Godot
  4.7.2 download → cargo-ndk Android build → Xvfb import →
  `--export-debug` signed APK containing
  `lib/arm64-v8a/libcheckers_godot.so`), with the local SDK's
  preinstalled NDK 27.3.x standing in for the pinned
  sdkmanager-installed 27.2.12479018 and the host JDK for
  setup-java's temurin 17.
