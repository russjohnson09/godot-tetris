# Build scripts

## `Dockerfile` — Ubuntu build environment for Rust + Godot

`Dockerfile` builds a single Ubuntu-based image that can build everything
in this repository:

- the Rust workspaces under `rust/` with `cargo`
  (`rust/tetris`, `rust/othello`, `rust/openrouter_chat`, including the
  `ggez` apps and the GDExtension `cdylib`s), and
- the Godot projects (`godot-tetris/`, `godot_othello/`,
  `godot_openrouter_chat/`) with the headless `godot` editor — importing
  projects and exporting them, including the Android APK export.

The Dockerfile copies nothing from the build context; everything is
downloaded and installed during the image build, so you mount this
repository into the container at run time (see below).

For recording videos of Godot projects being played, headlessly and
with audio, see
[`Dockerfile.record`](#dockerfilerecord--generic-headless-video-recorder)
below — the standard recorder used by `.github/workflows/record-assets.yml`.
For a focused example that bakes `godot_othello` (with its Rust
GDExtension) into the image, see
[`Dockerfile.record-video`](#dockerfilerecord-video--example-build-a-godot-project-and-record-gameplay).

### What is installed

| Component | Details |
| --- | --- |
| Base | `ubuntu:24.04` |
| System packages | `build-essential`, `pkg-config`, `clang`/`libclang-dev`, `cmake`, `ninja-build`, `libssl-dev` + `perl` (OpenSSL for `openssl-sys`, used via reqwest's default `native-tls` feature in `rust/openrouter_chat/app`), `curl`/`wget`/`git`/`unzip`/`xz-utils`, `python3`, `file` |
| Native/-dev libraries for the Rust crates | SDL2, ALSA and PulseAudio (`libsdl2-dev`, `libasound2-dev`, `libpulse-dev` — for `ggez`/`sdl2-sys`/`rodio` in `rust/tetris/app` and `rust/othello`), X11/Wayland/EGL/GL/Vulkan headers (`libx11-dev`, `libwayland-dev`, `libegl1-mesa-dev`, `libvulkan-dev`, …), `libudev-dev`, `libdrm-dev` |
| Runtime libraries for the Godot editor | X11/Wayland client libraries, `libfontconfig1`, `libdbus-1-3`, GL/EGL/Vulkan, ALSA/PulseAudio, `fonts-dejavu-core`, and `xvfb` (so non-headless editor runs work under `xvfb-run` with no display) |
| Java | OpenJDK 17 (`openjdk-17-jdk-headless`, `JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64`) — required by `sdkmanager` and by Godot's Android export |
| Rust | [`rustup`](https://rustup.rs), toolchain `stable` by default, `--profile minimal` plus `rustfmt` and `clippy`; the `aarch64-linux-android` target is pre-installed for the Android GDExtension cross-builds |
| `cargo-ndk` | Installed with `cargo install cargo-ndk --locked` (Android SDK images only, see below) |
| Godot | Official **non-mono** Godot `4.7.2.stable` Linux editor at `/usr/local/bin/godot` (also symlinked as `godot-4`), plus the matching export templates for **all** platforms unzipped to `/root/.local/share/godot/export_templates/4.7.2.stable/` |
| Android SDK/NDK (default) | Google command-line tools + `sdkmanager` packages: `platform-tools`, `build-tools;35.0.1`, `platforms;android-35`, `ndk;27.2.12479018` under `/opt/android-sdk`, with licenses pre-accepted (`ANDROID_SDK_ROOT`, `ANDROID_NDK_HOME`). The headless editor is preconfigured (`/root/.config/godot/editor_settings-4.7.tres`) with the JDK/SDK paths and a generated throwaway debug keystore; `GODOT_ANDROID_KEYSTORE_DEBUG_*`/`_RELEASE_*` env vars point at it |

The Godot/Android versions are pinned in
`.github/workflows/build-extensions.yml` (stable Rust +
`aarch64-linux-android` + pinned NDK). Keep them in sync when
bumping versions. The editor is the official non-mono build on purpose: the
snap/distro mono build is what produced the export-template errors recorded
in `../ANDROID_BUILD_ERRORS.MD`.

Note the image is large (several GB — roughly 7 GB without the Android SDK,
over 10 GB with it, dominated by the NDK and the Godot export templates) and
building it needs network access.

### Build args

| Arg | Default | Meaning |
| --- | --- | --- |
| `GODOT_VERSION` | `4.7.2` | Godot `<major.minor.patch>` stable release to download (editor + matching export templates, from `github.com/godotengine/godot/releases`). Must match a project's `config/features` in its `project.godot` (the 4.7 projects use the default; build a second image with e.g. `--build-arg GODOT_VERSION=<4.6.x patch release>` for `godot-tetris/`, which declares `4.6`) |
| `RUST_TOOLCHAIN` | `stable` | rustup toolchain channel to install |
| `INCLUDE_ANDROID_SDK` | `true` | `false` skips the Android SDK/NDK, `cargo-ndk`, and the Godot Android editor settings/keystore (much smaller/faster; host Rust builds and non-Android Godot work still function, Android exports do not) |
| `ANDROID_NDK_VERSION` | `27.2.12479018` | NDK version installed by `sdkmanager` (also sets `ANDROID_NDK_HOME`) |
| `ANDROID_BUILD_TOOLS_VERSION` | `35.0.1` | build-tools version installed by `sdkmanager` (also added to `PATH` for `apksigner`) |
| `ANDROID_PLATFORM_VERSION` | `35` | `platforms;android-<version>` installed by `sdkmanager` |
| `ANDROID_CMDLINE_TOOLS_VERSION` | `11076708` | Version of Google's `commandlinetools-linux-<version>_latest.zip` used to bootstrap `sdkmanager` |
| `JAVA_VERSION` | `17` | OpenJDK major version (`JAVA_HOME` is derived from it) |

### Building the image

From the repository root:

```bash
docker build -f build-scripts/Dockerfile -t godot-tetris/build-env:latest .
```

Examples: a smaller image without Android support, or with a different
Godot release:

```bash
docker build -f build-scripts/Dockerfile --build-arg INCLUDE_ANDROID_SDK=false \
  -t godot-tetris/build-env:no-android .
docker build -f build-scripts/Dockerfile --build-arg GODOT_VERSION=<4.6.x patch release> \
  -t godot-tetris/build-env:godot-4.6 .
```

### Using the image

Mount the repository at `/workspace` (the image's workdir) and run the build
command directly, or start an interactive shell:

```bash
docker run --rm -it -v "$PWD:/workspace" godot-tetris/build-env:latest bash
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build --manifest-path rust/tetris/Cargo.toml
```

Shell examples are bash/zsh; on Windows use PowerShell's `$PWD` equivalent
for the volume path as usual.

#### Build the Rust projects

```bash
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build --manifest-path rust/tetris/Cargo.toml
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build --manifest-path rust/othello/Cargo.toml
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build --manifest-path rust/openrouter_chat/Cargo.toml
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo test -p tetris_core --manifest-path rust/tetris/Cargo.toml
```

#### Import a Godot project (headless)

Build the project's host GDExtension first, so the `.so` its
`.gdextension` file declares for `linux.debug.x86_64` exists, then import:

```bash
# e.g. godot_openrouter_chat:
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build -p openrouter_chat_godot --manifest-path rust/openrouter_chat/Cargo.toml
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  godot --headless --import --path godot_openrouter_chat
```

Skipping the extension build makes the editor log
`Can't open dynamic library: …/target/debug/lib<extension>.so` — an import
still completes, but the extension's classes will be missing. Errors such
as `Could not find type "TetrisCore"` when importing `godot-tetris/` are
pre-existing: its `.gdextension` declares only Windows `.dll` libraries, so
there is no Linux library for the editor to load.

For editor runs that need a display (rather than `--headless`), `xvfb` is
installed:

```bash
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  xvfb-run -a godot --import --path godot_openrouter_chat
```

#### Export the Android APK

This is the verified end-to-end path (the same steps as
`build-godot-openrouter-chat-android.yml`). The
`android.debug.arm64`/`android.release.arm64` entries in
`godot_openrouter_chat/OpenRouterChatGodot.gdextension` point at
`rust/openrouter_chat/target/debug/libopenrouter_chat_godot.so`, so the
Android library is staged there after the cross-build:

```bash
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest bash -c '
  set -e
  cd rust/openrouter_chat && cargo ndk -t arm64-v8a build -p openrouter_chat_godot
  mkdir -p target/debug
  cp target/aarch64-linux-android/debug/libopenrouter_chat_godot.so \
     target/debug/libopenrouter_chat_godot.so
  mkdir -p ../../godot_openrouter_chat/build'
docker run --rm -v "$PWD:/workspace" -w /workspace/godot_openrouter_chat \
  godot-tetris/build-env:latest \
  godot --headless --export-debug Android build/godot_openrouter_chat.apk
```

Notes:

- Run the export with the project directory as the working directory
  (`-w …/godot_openrouter_chat`) and an output path relative to it; the
  output directory (`build/`) must exist first. Use `--export-release`
  (and a `--release` `cargo ndk` build staged from
  `target/aarch64-linux-android/release/`) for a release-profile APK.
- While the staged file holds the *Android* (aarch64) library, the x86_64
  editor may log `Can't open dynamic library` for `linux.debug.x86_64`
  during the export scan. That is non-fatal — Godot still embeds the
  Android library and exits 0. Rebuild the host library
  (`cargo build -p openrouter_chat_godot …`) before next opening the
  project in the editor on Linux.
- The APK is signed with the throwaway debug keystore generated in the
  image (also used for release exports via the
  `GODOT_ANDROID_KEYSTORE_RELEASE_*` env vars — see the Dockerfile).
  Supply a real release keystore through your own env/secrets before
  distributing a release APK.

#### Other exports

All Godot export templates (Android, Linux, Windows, macOS, Web, iOS) are
installed, so any preset in a project's `export_presets.cfg` can be built
with `godot --headless --export-debug "<preset>" <output-path>` from the
project directory. One limitation: exporting a preset for a platform whose
GDExtension library you have not built fails when Godot copies that
library. In particular, the `Windows Desktop` preset in
`godot_openrouter_chat/export_presets.cfg` needs a Windows
`openrouter_chat_godot.dll` built on Windows (this Linux image has no
Windows Rust target), so that export fails at the "copy shared object"
step even though the Windows Godot template itself is present. Android and
Linux `.so` libraries are built by the commands above.

## `Dockerfile.record-video` — example: build a Godot project and record gameplay

`Dockerfile.record-video` is a small, self-contained example (built
from the repository root) that builds `godot_othello` and, when run,
records an MP4 video of the game being played — no GPU, host display,
X server, or sound device required. Unlike the general build
environment above it copies the project sources into the image, skips
the export templates and Android SDK, and "plays" the game itself.

```bash
docker build -f build-scripts/Dockerfile.record-video \
  -t godot-tetris/record-video:example .
docker run --rm -v "$PWD/recordings:/out" godot-tetris/record-video:example
# -> ./recordings/godot_othello_gameplay.mp4  (H.264, 1152x648, 30 fps)
```

### How it works

1. The image installs Rust and the Godot 4.7.2 editor on Ubuntu 24.04,
   copies `godot_othello/` plus the Rust crates its GDExtension needs
   (`rust/othello/`, `rust/soundboard/`), builds the extension with
   `cargo build -p othello_godot`, and imports the project.
2. At run time, `record-game-video.sh` starts an Xvfb virtual display
   sized to the game window, starts `ffmpeg` capturing it
   (`x11grab` → libx264 MP4), and launches the project on that display
   (Mesa llvmpipe provides software OpenGL).
3. It then plays the game by sending keystrokes with `xdotool`. For
   `godot_othello` `INPUT_KEYS="1 2 Return"` (set via the image's `ENV`)
   toggles both players to AI and starts the game, so the recording
   shows a full AI-vs-AI match playing itself. The game window is found
   by the Godot process ID (with `GODOT_WINDOW_TITLE` as fallback), and
   keyboard focus is verified with `xdotool getwindowfocus` before
   every key — see the gotchas below.
4. After the gameplay seconds elapse it stops Godot and `ffmpeg`
   (SIGINT) so the MP4 is finalised, and prints an `ffprobe` summary.

### Configuration

All settings are environment variables read by `record-game-video.sh`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `GODOT_PROJECT_DIR` | *(required)* | Project to run (the image sets `/workspace/godot/othello`) |
| `RECORD_SECONDS` | `20` | Seconds recorded after startup/keys |
| `INPUT_KEYS` | `1 2 Return` (image `ENV`) | Space-separated `xdotool` key names sent, in order; empty sends nothing |
| `RECORD_OUTPUT` | `/out/godot_othello_gameplay.mp4` (image `ENV`) | Output path inside the container (mount a host dir at `/out`) |
| `GODOT_WINDOW_TITLE` | *(unset)* | Optional window-title substring fallback; the window is normally found by process ID |
| `STARTUP_WAIT` | `6` | Seconds to let Godot open before sending keys |
| `KEY_DELAY` | `0.7` | Seconds between keystrokes |
| `WIDTH` / `HEIGHT` / `FPS` | `1152` / `648` / `30` | Virtual display and capture size/framerate — match the project's window size |
| `GODOT_MAX_FPS` | same as `FPS` | Caps the game's rendered fps; llvmpipe renders ~180 fps uncapped and x11grab then samples unevenly-spaced frames (judder). Matching it to `FPS` gives one captured frame per rendered frame |
| `AUDIO` | `1` | Record audio via a PulseAudio null sink; auto-disabled when pulseaudio is not installed (this image has none, so it stays video-only) |
| `IMPORT` | `0` (image `ENV`) | `1` runs `godot --import` before recording (for freshly mounted sources) |

Shorter/longer clips, e.g.:

```bash
docker run --rm -e RECORD_SECONDS=60 -v "$PWD/recordings:/out" \
  godot-tetris/record-video:example
```

### Container gotchas found while testing this example

- **Import under Xvfb, not `--headless`.** With the official non-mono
  editor in a bare container, `godot --headless --import` aborts
  (SIGABRT, no error message) while loading the editor layout and
  instantiating `OthelloCore` from `main.tscn`; the identical import
  succeeds under `xvfb-run` (the Dockerfile uses
  `xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy
  --import …`). A minimal extension-free project imports headlessly
  fine, so this is specific to loading this scene/extension.
- **No sound card → ALSA `null` device.** The image writes
  `/etc/asound.conf` pointing the default PCM at `null`, so the
  soundboard's rodio/cpal sink opens successfully and discards its
  samples instead of failing in a container with no audio hardware.
  The recording is video-only either way; `--audio-driver Dummy` keeps
  Godot's own audio server out of the recording run too.
- **Verify keyboard focus before every key.** Keystrokes sent with a
  fixed startup sleep alone were silently lost: Godot (re)maps/grabs
  focus a few seconds after launch under llvmpipe, and Xvfb has no
  window manager to keep focus on the game. The script now calls
  `xdotool windowfocus --sync` and checks `getwindowfocus` before each
  key, parking the pointer over the window as well.

### Adapting it to another project

- Change the `COPY` sources, the `cargo build` manifest/package, and
  the import path in `Dockerfile.record-video` to your project and its
  extension (or drop the cargo step for a GDScript-only project).
- Set `GODOT_PROJECT_DIR`, `WIDTH`/`HEIGHT` (match the project window
  size), `GODOT_WINDOW_TITLE`, and `INPUT_KEYS` for that game. The
  shipped defaults play the key-driven `godot_othello` menu; a
  mouse-driven game needs `xdotool mousemove`/`click` steps added to
  `record-game-video.sh` in place of (or in addition to) the keys.
- The example *runs* the project with the editor binary, so no export
  preset/templates are needed. To record an exported standalone build
  instead, install the matching export templates as in `Dockerfile`
  above and launch the exported executable on the Xvfb display.

Limitations: this example image has no PulseAudio, so its recordings
stay video-only (the script auto-disables audio when `pulseaudio` is
absent — use `Dockerfile.record` for audio); the game's Rust-side
sounds are discarded via the ALSA `null` device regardless; rendering
is software OpenGL (llvmpipe), so heavy games may run slower than real
time on weak CI machines; the recording length is wall-clock
(`RECORD_SECONDS` plus startup/key time).

For games that need no input at all, Godot's built-in `--write-movie`
mode (`godot --help`) renders frames to a video file directly and is
simpler; this example uses screen capture because it records real,
input-driven play.

### Working with the mounted repository

- **Runs as root by default.** The Godot templates, editor settings, and
  keystore live under `/root`, so the container runs as root. Files the
  builds create in the mounted repository (`target/`, `.godot/`, `build/`)
  are therefore owned by root on the host; remove them with e.g.
  `docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest rm -rf rust/tetris/target …`
  if your host user cannot.
- **Running as another user** (`--user $(id -u):$(id -g)`) breaks the
  `/root`-based Godot paths (templates/editor settings are unreachable).
  Point `HOME` at a writable directory containing copies of
  `~/.local/share/godot/export_templates/<version>.stable/` (and the
  editor settings/keystore for Android exports) before running the editor.
- **Caching between runs:** with `--rm` the container's `/root/.cargo`
  registry downloads are discarded each run (the `target/` directories in
  the mounted repository persist). To keep the crate cache, add a named
  volume, e.g. `-v godot-tetris-cargo-cache:/root/.cargo/registry`.
- Nothing in the image is tied to this repository layout beyond the
  versions above — the defaults are mostly useful for the projects and
  workflows in this repo; override the build args for other projects.

## `Dockerfile.record` — generic headless video recorder

`Dockerfile.record` is the standard way to record videos of the
Godot projects in this repo: a toolchain-only image (Godot editor +
Xvfb + ffmpeg + xdotool + PulseAudio + Mesa llvmpipe, no Rust, no
baked-in project sources) that records whatever repo is mounted at
`/workspace` at run time. It is what
[`.github/workflows/record-assets.yml`](../.github/workflows/record-assets.yml)
uses to produce per-project MP4 artifacts on every push to main.

```bash
docker build -f build-scripts/Dockerfile.record -t godot-tetris/record:latest .
docker run --rm \
  -v "$PWD:/workspace" -v "$PWD/recordings:/out" \
  -e GODOT_PROJECT_DIR=/workspace/godot/marbles \
  -e WIDTH=1024 -e HEIGHT=768 \
  -e RECORD_OUTPUT=/out/marbles.mp4 \
  -e RECORD_SECONDS=20 \
  godot-tetris/record:latest
# -> ./recordings/marbles.mp4  (H.264 1024x768 + AAC audio track)
```

On Git Bash (Windows), prefix `docker run` arguments containing
container paths with `MSYS_NO_PATHCONV=1`, or Git Bash rewrites
`/workspace` and `/out` into Windows paths.

### How it differs from `Dockerfile.record-video`

- **No sources baked in** — the repo is mounted at `/workspace`, so a
  single image records any project. `record-game-video.sh` runs
  `godot --import` first (`IMPORT=1`, the default) so a fresh checkout
  is runnable; the resulting `.godot/` cache is gitignored.
- **Audio is recorded.** When `AUDIO=1` (default) and `pulseaudio` is
  installed, the script starts a PulseAudio daemon with a `null` sink
  (no sound card needed), makes it the default sink, and captures its
  monitor with ffmpeg's `pulse` input alongside the `x11grab` video.
  Godot runs with its normal PulseAudio driver, so in-engine sounds
  (e.g. `godot/bpm`'s `tap.wav`) are audible in the MP4. `/etc/asound.conf`
  additionally routes ALSA clients through PulseAudio for extensions
  that use ALSA directly.
- **Window lookup by PID.** The game window is found via
  `xdotool search --pid` on the Godot process, so window titles with
  suffixes like `(DEBUG)` can't break focus; `GODOT_WINDOW_TITLE`
  remains as a fallback.
- **No input needed by default.** `INPUT_KEYS` defaults to empty —
  projects that play themselves (marbles, ui_examples) need nothing;
  set `INPUT_KEYS` (or a repeated key) for interactive ones.

Projects with a Rust GDExtension (`godot/othello`, `godot/tetris`, …)
still need their Linux `.so` built before recording — either use the
project-specific image pattern of `Dockerfile.record-video`, or build
the extension in a builder stage/container and mount the repo with the
libraries in place.

| Build arg | Default | Meaning |
| --- | --- | --- |
| `GODOT_VERSION` | `4.8` | Godot `<major.minor>` stable release (`github.com/godotengine/godot/releases`) |

All other recorder settings (`GODOT_PROJECT_DIR`, `WIDTH`/`HEIGHT`,
`RECORD_SECONDS`, `INPUT_KEYS`, `AUDIO`, `IMPORT`, …) are run-time
environment variables — see the `record-game-video.sh` header and the
configuration table above.

## `Dockerfile.ggez-media` — ggez screenshots and videos, headlessly

`Dockerfile.ggez-media` is the Rust-side counterpart of
`Dockerfile.record`: a toolchain-only image (Rust + the
`setup-native-deps` package set + Xvfb/xdotool/ffmpeg/Mesa llvmpipe)
that runs the repo's own capture scripts against whatever checkout is
mounted at `/workspace`. It exists so local screenshot/video runs use
the same toolchain and dependencies as the `rust-assets` job in
[`.github/workflows/record-assets.yml`](../.github/workflows/record-assets.yml)
— same scripts, same packages, same Xvfb/ffmpeg stack — instead of
requiring a Linux/WSL host setup that can drift from CI.

```bash
docker build -f build-scripts/Dockerfile.ggez-media \
  -t godot-tetris/ggez-media:latest .

# Screenshots -> rust/<game>/screenshots/<game>.png
docker run --rm -v "$PWD:/workspace" godot-tetris/ggez-media:latest \
  bash build-scripts/capture-ggez-screenshots.sh

# Videos -> recordings/rust/<game>.mp4
docker run --rm -v "$PWD:/workspace" godot-tetris/ggez-media:latest \
  bash build-scripts/record-ggez-videos.sh
```

On Git Bash (Windows), prefix `docker run` arguments containing
container paths with `MSYS_NO_PATHCONV=1`, or Git Bash rewrites
`/workspace` into a Windows path.

To refresh the committed `docs/screenshots/rust_<game>.png` copies
after a capture run, use the same mapping the workflow's staging step
uses:

```bash
for png in rust/*/screenshots/*.png; do
  game="$(basename "$(dirname "$(dirname "$png")")")"
  cp "$png" "docs/screenshots/rust_${game}.png"
done
```

Caveats:

- `cargo build` writes Linux binaries into the mounted repo's
  `target/` directories; on a Windows host checkout that mixes ELF
  artifacts into the dirs native builds use (cargo rebuilds on
  platform-fingerprint change; `cargo-clean-all.sh` reclaims space).
- `rust/othello`'s sprites/sounds are Git LFS — `git lfs pull` on the
  host first, or the othello capture fails its LFS-pointer check.
- First run compiles the whole `rust/` workspace; keep the crate cache
  with `-v godot-tetris-cargo-cache:/root/.cargo/registry`.
- The image has no entrypoint — pass the script to `bash` as shown.
  `RECORD_SECONDS`, `SCREENSHOT_TIMEOUT`, etc. are the scripts' own
  environment variables.

| Build arg | Default | Meaning |
| --- | --- | --- |
| `RUST_TOOLCHAIN` | `stable` | rustup toolchain channel (matches `rust/rust-toolchain.toml`) |

## `Dockerfile.html-screenshot` — pinned headless Chrome for HTML→PNG renders

`Dockerfile.html-screenshot` is a minimal image (digest-pinned
`ubuntu:24.04` + Chrome for Testing pinned by `CHROME_VERSION` +
the `fonts-dejavu-core`/`fonts-liberation` font packages) that renders
an HTML file to a PNG screenshot. It exists so committed diagram images
like `docs/game_docs/gdd/klondike/board_setup.png` come out
byte-identical on any machine — the same Chrome build, the same font
packages, and fixed rendering flags (`--force-device-scale-factor=1`,
`--disable-lcd-text`, `--hide-scrollbars`) regardless of host.

```bash
docker build -f build-scripts/Dockerfile.html-screenshot \
  -t godot-tetris/html-screenshot:latest .

./build-scripts/render-html-screenshot.sh \
  docs/game_docs/gdd/klondike/board_setup.html \
  docs/game_docs/gdd/klondike/board_setup.png \
  1040,620
```

`render-html-screenshot.sh` mounts the repo at `/src` (so relative
`@font-face`/image URLs inside the HTML resolve) and works on Git Bash,
Linux, and macOS. Rendering locally with a desktop Chrome "works" but
produces a different PNG — the Docker render is canonical.

Reproducibility caveats:

- Bump `CHROME_VERSION` or the pinned base digest only deliberately;
  after either change, re-render affected PNGs and commit them.
- HTML that needs fonts must load them via `@font-face` from files in
  the repo (as `board_setup.html` does with Lato) or rely on the image's
  fixed package set — never on host-installed fonts.

| Build arg | Default | Meaning |
| --- | --- | --- |
| `CHROME_VERSION` | `159.0.8154.112` | Chrome for Testing version (see `last-known-good-versions.json` under `googlechromelabs.github.io/chrome-for-testing`) |

## `rust/example_godot_extension/Dockerfile.android` — example: build just the Android `.so` for a Rust GDExtension

For a minimal example that cross-compiles **only the shared library** of a
Rust GDExtension for Android — no Godot editor, export templates, JDK or SDK
packages — see
[`../rust/example_godot_extension/Dockerfile.android`](../rust/example_godot_extension/Dockerfile.android),
which lives next to the bare-minimum example extension it builds
(`rust/example_godot_extension`, used by `godot_example_extension/`). Its
build context is that crate directory; it installs Rust + the matching Rust
Android target and the Android NDK (r27c / `27.2.12479018`, the same NDK this
`Dockerfile` and `.github/workflows/build-extensions.yml` pin) plus
`cargo-ndk`, builds with `cargo ndk -t arm64-v8a`, and on run copies
`libexample_godot_extension.so` (ARM aarch64 ELF) to a mounted `/out`
directory for staging at the `android.*.arm64` path the project's
`.gdextension` file declares. Use the general `Dockerfile` above (or the
example Android workflow) for the subsequent Godot APK export.
`CARGO_PROFILE` (`debug`/`release`), `ANDROID_ABI`/`ANDROID_TARGET`
(`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) and `ANDROID_NDK_ZIP` are build
args — see that Dockerfile's header and
`../rust/example_godot_extension/README.MD`.

```bash
docker build -f rust/example_godot_extension/Dockerfile.android \
  -t example-godot-extension/android:example \
  rust/example_godot_extension
mkdir -p out
docker run --rm -v "$PWD/out:/out" example-godot-extension/android:example
# -> ./out/libexample_godot_extension.so  (stage it per the crate README)
```

## `cargo-clean-all.sh` — `cargo clean` for every project under `rust/`

The repo has dozens of independent Cargo projects under `rust/`, each
with its own `target/` directory, so building everything duplicates
dependencies many times over (see
[`../docs/REDUCE_DUPLICATE_DEPS.MD`](../docs/REDUCE_DUPLICATE_DEPS.MD)).
`cargo-clean-all.sh` is the manual escape hatch for reclaiming that
disk:

```bash
build-scripts/cargo-clean-all.sh --dry-run   # list workspaces + sizes; delete nothing
build-scripts/cargo-clean-all.sh             # actually run cargo clean
build-scripts/cargo-clean-all.sh --dry-run path/to/other/tree   # scan a different tree
```

It scans for `Cargo.toml` files, resolves each one's workspace root
and target directory with `cargo metadata --offline --no-deps`
(falling back to the nearest ancestor declaring `[workspace]`), and
runs `cargo clean` **once per distinct workspace root** — member
crates (`core/`, `app/`, `gui/`, …) share the root's `target/`, so
per-crate cleaning would be redundant. Workspaces whose `target/`
directory does not exist are skipped ("where necessary"); a failure
cleaning one project is reported, the rest are still attempted, and
the script exits non-zero at the end if anything failed. The summary
line reports how many workspaces were cleaned/skipped and the total
space reclaimed.
