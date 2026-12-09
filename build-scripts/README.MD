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

The Godot/Android versions deliberately mirror
`example_workflows/build-godot-openrouter-chat-android.yml` (Godot 4.7.2,
JDK 17, build-tools 35.0.1, platform android-35, NDK 27.2.12479018,
`cargo-ndk`), which in turn matches `.github/workflows/build-extensions.yml`
(stable Rust + `aarch64-linux-android` + pinned NDK). Keep them in sync when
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
`example_workflows/build-godot-openrouter-chat-android.yml`). The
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
