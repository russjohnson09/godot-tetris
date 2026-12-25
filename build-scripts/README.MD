# Build scripts

## `Dockerfile` — Ubuntu build environment for Rust + Godot

`Dockerfile` builds a single Ubuntu-based image that can build everything
in this repository:

- the Rust workspaces under `rust/` with `cargo` — the
  `godot/board_games` GDExtension `cdylib`s plus their support crates
  (the retired game prototypes live under `archive/rust/`), and
- the Godot projects under `godot/` (e.g. `godot/board_games/`)
  with the headless `godot` editor — importing projects and exporting
  them, including the Android APK export.

The Dockerfile copies nothing from the build context; everything is
downloaded and installed during the image build, so you mount this
repository into the container at run time (see below).

For recording videos of Godot projects being played, headlessly and
with audio, see
[`Dockerfile.record`](#dockerfilerecord--generic-headless-video-recorder)
below — the standard recorder used by `.github/workflows/record-assets.yml`.
The old `Dockerfile.record-video` othello example was retired to
`archive/build-scripts/` along with the ggez capture scripts
(`capture-ggez-screenshots.sh`, `record-ggez-videos.sh`,
`Dockerfile.ggez-media`) when the Rust prototypes moved to
`archive/rust/`.

### What is installed

| Component | Details |
| --- | --- |
| Base | `ubuntu:24.04` |
| System packages | `build-essential`, `pkg-config`, `clang`/`libclang-dev`, `cmake`, `ninja-build`, `libssl-dev` + `perl` (OpenSSL for `openssl-sys`-family crates), `curl`/`wget`/`git`/`unzip`/`xz-utils`, `python3`, `file` |
| Native/-dev libraries for the Rust crates | SDL2, ALSA and PulseAudio (`libsdl2-dev`, `libasound2-dev`, `libpulse-dev` — kept for the archived ggez prototypes and any rodio/cpal use), X11/Wayland/EGL/GL/Vulkan headers (`libx11-dev`, `libwayland-dev`, `libegl1-mesa-dev`, `libvulkan-dev`, …), `libudev-dev`, `libdrm-dev` |
| Runtime libraries for the Godot editor | X11/Wayland client libraries, `libfontconfig1`, `libdbus-1-3`, GL/EGL/Vulkan, ALSA/PulseAudio, `fonts-dejavu-core`, and `xvfb` (so non-headless editor runs work under `xvfb-run` with no display) |
| Java | OpenJDK 17 (`openjdk-17-jdk-headless`, `JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64`) — required by `sdkmanager` and by Godot's Android export |
| Rust | [`rustup`](https://rustup.rs), toolchain `stable` by default, `--profile minimal` plus `rustfmt` and `clippy`; the `aarch64-linux-android` target is pre-installed for the Android GDExtension cross-builds |
| `cargo-ndk` | Installed with `cargo install cargo-ndk --locked` (Android SDK images only, see below) |
| Godot | Official **non-mono** Godot `4.7.2.stable` Linux editor at `/usr/local/bin/godot` (also symlinked as `godot-4`), plus the matching export templates for **all** platforms unzipped to `/root/.local/share/godot/export_templates/4.7.2.stable/` |
| Android SDK/NDK (default) | Google command-line tools + `sdkmanager` packages: `platform-tools`, `build-tools;35.0.1`, `platforms;android-35`, `ndk;27.2.12479018` under `/opt/android-sdk`, with licenses pre-accepted (`ANDROID_SDK_ROOT`, `ANDROID_NDK_HOME`). The headless editor is preconfigured (`/root/.config/godot/editor_settings-4.7.tres`) with the JDK/SDK paths and a generated throwaway debug keystore; `GODOT_ANDROID_KEYSTORE_DEBUG_*`/`_RELEASE_*` env vars point at it |

The Godot/Android versions are pinned in
`.github/workflows/build-board-games-android.yml` (stable Rust +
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
  cargo build --manifest-path rust/checkers/Cargo.toml
```

Shell examples are bash/zsh; on Windows use PowerShell's `$PWD` equivalent
for the volume path as usual.

#### Build the Rust projects

```bash
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build --manifest-path rust/checkers/Cargo.toml
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build --manifest-path rust/chat_firebase/Cargo.toml
```

#### Import a Godot project (headless)

Build the project's host GDExtension first, so the `.so` its
`.gdextension` file declares for `linux.debug.x86_64` exists, then import:

```bash
# e.g. godot/board_games:
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  cargo build -p chess_godot --manifest-path rust/chess/chess_godot/Cargo.toml
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  godot --headless --import --path godot/board_games
```

Skipping the extension build makes the editor log
`Can't open dynamic library: …/target/debug/lib<extension>.so` — an import
still completes, but the extension's classes will be missing. `godot/`
projects whose Rust extensions were retired to `archive/rust/` (tetris,
othello, platformer, …) have no library to load and will log the same
missing-class errors — that is expected for the archived prototypes.

For editor runs that need a display (rather than `--headless`), `xvfb` is
installed:

```bash
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest \
  xvfb-run -a godot --import --path godot/board_games
```

#### Export the Android APK

The `android.debug.arm64`/`android.release.arm64` entries in the
`godot/board_games/*.gdextension` files point at each crate's
`target/aarch64-linux-android/<profile>/lib*.so`, so the Android
libraries are staged there after the cross-build (the
`build-board-games-android.yml` workflow automates all of this):

```bash
docker run --rm -v "$PWD:/workspace" godot-tetris/build-env:latest bash -c '
  set -e
  cd rust/chess/chess_godot && cargo ndk -t arm64-v8a build -p chess_godot
  mkdir -p target/debug
  cp target/aarch64-linux-android/debug/libchess_godot.so \
     target/debug/libchess_godot.so
  mkdir -p ../../godot/board_games/build'
docker run --rm -v "$PWD:/workspace" -w /workspace/godot/board_games \
  godot-tetris/build-env:latest \
  godot --headless --export-debug Android build/board_games.apk
```

Notes:

- Run the export with the project directory as the working directory
  (`-w …/godot/board_games`) and an output path relative to it; the
  output directory (`build/`) must exist first. Use `--export-release`
  (and a `--release` `cargo ndk` build staged from
  `target/aarch64-linux-android/release/`) for a release-profile APK.
- While the staged file holds the *Android* (aarch64) library, the x86_64
  editor may log `Can't open dynamic library` for `linux.debug.x86_64`
  during the export scan. That is non-fatal — Godot still embeds the
  Android library and exits 0. Rebuild the host library
  (`cargo build -p chess_godot …`) before next opening the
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
`godot/board_games/export_presets.cfg` needs Windows builds of its
GDExtension libraries (this Linux image has no Windows Rust target), so
those exports fail at the "copy shared object" step even though the
Windows Godot template itself is present. Android and Linux `.so`
libraries are built by the commands above.

## Archived ggez recording tooling

`Dockerfile.record-video` (the othello bake-in example), `Dockerfile.ggez-media`,
`capture-ggez-screenshots.sh`, and `record-ggez-videos.sh` were retired to
[`archive/build-scripts/`](../archive/build-scripts/) when the Rust prototypes
moved to [`archive/rust/`](../archive/rust/). `record-game-video.sh` remains the
gameplay driver used by `Dockerfile.record` below.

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

### Key properties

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

Projects with a Rust GDExtension (`godot/board_games` and the other
`godot/` projects that still have live crates under `rust/`) need their
Linux `.so` built before recording — build the extension in a builder
stage/container and mount the repo with the libraries in place.
`godot/` projects whose extensions were retired to `archive/rust/`
will fail to load them; the recorder treats that as a per-project
warning.

| Build arg | Default | Meaning |
| --- | --- | --- |
| `GODOT_VERSION` | `4.8` | Godot `<major.minor>` stable release (`github.com/godotengine/godot/releases`) |

All other recorder settings (`GODOT_PROJECT_DIR`, `WIDTH`/`HEIGHT`,
`RECORD_SECONDS`, `INPUT_KEYS`, `AUDIO`, `IMPORT`, …) are run-time
environment variables — see the `record-game-video.sh` header and the
configuration table above.

## Archived tooling

`Dockerfile.ggez-media` (ggez screenshots/videos) and
`rust/example_godot_extension/Dockerfile.android` (the minimal
GDExtension Android `.so` example) were retired to
[`archive/build-scripts/`](../archive/build-scripts/) and
[`archive/rust/example_godot_extension/`](../archive/rust/example_godot_extension/)
along with the prototypes they supported. For Android `.so` builds use
`rust/build-all.sh --android` or `.github/workflows/build-board-games-android.yml`.

## `cargo-clean-all.sh` — `cargo clean` for every project under `rust/`

The repo has fourteen independent Cargo projects under `rust/`, each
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
