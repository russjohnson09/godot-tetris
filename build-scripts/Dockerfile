# Build environment for this repository: Rust (cargo) + Godot 4 editor.
#
# Base image is Ubuntu LTS. It installs everything needed to:
#   * build the Rust workspaces under rust/ with cargo
#     (including the ggez/SDL2 apps and the GDExtension cdylibs), and
#   * import and export the Godot projects (godot-tetris/,
#     godot_othello/, godot_openrouter_chat/) with the headless
#     `godot` client, including the Android export used by
#     example_workflows/build-godot-openrouter-chat-android.yml.
#
# See build-scripts/README.MD for how to build the image and use it.
#
# Useful build args (all optional):
#   GODOT_VERSION            Godot "<major.minor.patch>" stable release to
#                            install (editor + matching export templates).
#                            Default 4.7.2, as pinned by
#                            example_workflows/build-godot-openrouter-chat-android.yml
#                            and matching config/features ("4.7") in
#                            godot_openrouter_chat/project.godot /
#                            godot_othello/project.godot. Override to the
#                            patch release matching a project's
#                            config/features, e.g.
#                            --build-arg GODOT_VERSION=<4.6.x patch release>
#   RUST_TOOLCHAIN           rustup toolchain channel (default: stable)
#   INCLUDE_ANDROID_SDK      true (default) installs the Android SDK
#                            (platform-tools, build-tools, platform, NDK)
#                            and cargo-ndk, and preconfigures the Godot
#                            editor for Android exports. (The
#                            aarch64-linux-android Rust target is always
#                            installed with Rust.) Set to false for a much
#                            smaller/faster image that can still build the
#                            host Rust crates and do non-Android Godot
#                            imports/exports.
#   ANDROID_NDK_VERSION, ANDROID_BUILD_TOOLS_VERSION,
#   ANDROID_PLATFORM_VERSION Versions installed by sdkmanager; keep in sync
#                            with the example Android workflow.
#   ANDROID_CMDLINE_TOOLS_VERSION
#                            Version of Google's command-line tools zip used
#                            to bootstrap sdkmanager.
#   JAVA_VERSION             OpenJDK major version (default 17, as Godot's
#                            Android export / the example workflow require).

FROM ubuntu:24.04

ARG GODOT_VERSION=4.7.2
ARG RUST_TOOLCHAIN=stable
ARG INCLUDE_ANDROID_SDK=true
ARG ANDROID_NDK_VERSION=27.2.12479018
ARG ANDROID_BUILD_TOOLS_VERSION=35.0.1
ARG ANDROID_PLATFORM_VERSION=35
ARG ANDROID_CMDLINE_TOOLS_VERSION=11076708
ARG JAVA_VERSION=17

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=Etc/UTC \
    CARGO_HOME=/root/.cargo \
    RUSTUP_HOME=/root/.rustup \
    JAVA_HOME=/usr/lib/jvm/java-${JAVA_VERSION}-openjdk-amd64 \
    ANDROID_SDK_ROOT=/opt/android-sdk \
    PATH=/root/.cargo/bin:/usr/local/bin:/opt/android-sdk/cmdline-tools/latest/bin:/opt/android-sdk/platform-tools:/opt/android-sdk/build-tools/${ANDROID_BUILD_TOOLS_VERSION}:${PATH}

# System dependencies, in groups:
#   * base tools: curl/wget/git/unzip/... used by rustup, sdkmanager and
#     the Godot download below, plus python3 for misc build scripts;
#   * Rust/C toolchain: build-essential, pkg-config, clang/libclang
#     (for *-sys / bindgen crates), cmake/ninja (for crates that drive a
#     CMake build), libssl-dev + perl (for openssl-sys, used via reqwest's
#     default native-tls feature in rust/openrouter_chat/app);
#   * native libraries the Rust crates link against on Linux: SDL2, ALSA
#     and PulseAudio (ggez / rodio in rust/tetris/app and rust/othello),
#     X11/Wayland/EGL/GL/Vulkan headers (SDL2 and wgpu/ggez), libudev and
#     libdrm (input/gamepad hotplug);
#   * runtime libraries the headless Godot editor binary needs even with
#     --headless (X11/Wayland client libs, fontconfig, dbus, GL/EGL/Vulkan,
#     ALSA/Pulse), plus xvfb so non-headless editor runs can use
#     `xvfb-run` instead of a real display;
#   * OpenJDK (required by sdkmanager and by Godot's Android export).
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
        ca-certificates curl wget git file unzip zip xz-utils tar gzip \
        perl procps python3 \
        build-essential pkg-config clang libclang-dev cmake ninja-build \
        libssl-dev \
        libsdl2-dev libasound2-dev libpulse-dev libudev-dev libdrm-dev \
        libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxfixes-dev \
        libxi-dev libxinerama-dev libxkbcommon-dev \
        libwayland-dev wayland-protocols \
        libegl1-mesa-dev libgl1-mesa-dev libvulkan-dev \
        libxkbcommon0 libfontconfig1 libdbus-1-3 \
        libgl1 libegl1 libvulkan1 libasound2t64 libpulse0 libudev1 \
        fonts-dejavu-core xvfb \
        "openjdk-${JAVA_VERSION}-jdk-headless" \
 && rm -rf /var/lib/apt/lists/*

# Rust (stable by default) via rustup, plus rustfmt/clippy and the Android
# target used by the GDExtension cross-builds. cargo-ndk (which drives
# cargo with the NDK toolchain) is only useful with the Android SDK, so it
# is installed with that below.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path \
            --default-toolchain "${RUST_TOOLCHAIN}" \
            --profile minimal \
            --component rustfmt --component clippy \
 && rustup target add aarch64-linux-android \
 && cargo --version && rustc --version

# Godot editor (official non-mono Linux build) + matching export templates.
#
# Do NOT use a distro/snap `godot` package here: the snap build is the
# *mono* editor and puts its templates under a snap-confined path, which
# is exactly the failure recorded in ANDROID_BUILD_ERRORS.MD. The
# templates are unzipped to the location a regular (non-snap) install
# looks, $HOME/.local/share/godot/export_templates/<version>.stable/,
# with *all* template platforms (Android, Linux, Windows, ...) so any
# preset in a project's export_presets.cfg can be built. The binary runs
# as root by default in this image, so HOME=/root matches that path; if
# you run the container as another user, set HOME (or XDG_DATA_HOME) to a
# writable directory and re-install/copy the templates there first (see
# build-scripts/README.MD).
RUN set -eux; \
    base_url="https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}-stable"; \
    tmp_dir="$(mktemp -d)"; \
    curl -fL -o "${tmp_dir}/godot.zip" \
        "${base_url}/Godot_v${GODOT_VERSION}-stable_linux.x86_64.zip"; \
    unzip -q "${tmp_dir}/godot.zip" -d "${tmp_dir}/godot"; \
    install -D -m 0755 \
        "${tmp_dir}/godot/Godot_v${GODOT_VERSION}-stable_linux.x86_64" \
        /usr/local/bin/godot; \
    ln -sf godot /usr/local/bin/godot-4; \
    curl -fL -o "${tmp_dir}/templates.tpz" \
        "${base_url}/Godot_v${GODOT_VERSION}-stable_export_templates.tpz"; \
    templates_dir="/root/.local/share/godot/export_templates/${GODOT_VERSION}.stable"; \
    mkdir -p "${templates_dir}"; \
    unzip -q "${tmp_dir}/templates.tpz" -d "${tmp_dir}/templates"; \
    cp -r "${tmp_dir}/templates/templates/." "${templates_dir}/"; \
    test -f "${templates_dir}/android_debug.apk"; \
    test -f "${templates_dir}/android_release.apk"; \
    rm -rf "${tmp_dir}"; \
    godot --version

# Android SDK/NDK + cargo-ndk (skipped when INCLUDE_ANDROID_SDK=false).
#
# sdkmanager itself needs a JDK, hence OpenJDK above. The packages and
# versions mirror example_workflows/build-godot-openrouter-chat-android.yml
# (platform-tools, the exact build-tools/platform Godot's export validates,
# and the pinned NDK cargo-ndk points the Rust Android targets at). Licenses
# are accepted non-interactively so `sdkmanager` works in image builds and
# later scripted runs. Afterwards the headless editor is pointed at the JDK
# and SDK and given a throwaway debug keystore, mirroring the "Configure
# Godot editor Android settings" step of that workflow, so
# `godot --headless --export-debug Android ...` works out of the box.
ENV ANDROID_NDK_HOME=/opt/android-sdk/ndk/${ANDROID_NDK_VERSION}
RUN set -eux; \
    if [ "${INCLUDE_ANDROID_SDK}" != "true" ]; then \
        echo "INCLUDE_ANDROID_SDK=${INCLUDE_ANDROID_SDK}: skipping Android SDK/NDK"; \
        exit 0; \
    fi; \
    mkdir -p "${ANDROID_SDK_ROOT}/cmdline-tools"; \
    curl -fL -o /tmp/android-cmdline-tools.zip \
        "https://dl.google.com/android/repository/commandlinetools-linux-${ANDROID_CMDLINE_TOOLS_VERSION}_latest.zip"; \
    unzip -q /tmp/android-cmdline-tools.zip -d "${ANDROID_SDK_ROOT}/cmdline-tools"; \
    mv "${ANDROID_SDK_ROOT}/cmdline-tools/cmdline-tools" \
       "${ANDROID_SDK_ROOT}/cmdline-tools/latest"; \
    rm -f /tmp/android-cmdline-tools.zip; \
    yes | sdkmanager --licenses >/dev/null; \
    sdkmanager "platform-tools" \
               "build-tools;${ANDROID_BUILD_TOOLS_VERSION}" \
               "platforms;android-${ANDROID_PLATFORM_VERSION}" \
               "ndk;${ANDROID_NDK_VERSION}"; \
    cargo install cargo-ndk --locked; \
    keystore_dir="/root/.local/share/godot/keystores"; \
    mkdir -p "${keystore_dir}" /root/.config/godot; \
    if [ ! -f "${keystore_dir}/debug.keystore" ]; then \
        "${JAVA_HOME}/bin/keytool" -genkeypair \
            -keystore "${keystore_dir}/debug.keystore" \
            -storepass android -keypass android \
            -alias androiddebugkey -keyalg RSA -keysize 2048 \
            -validity 10000 \
            -dname "CN=Android Debug,O=Android,C=US"; \
    fi; \
    printf '%s\n' \
        '[gd_resource type="EditorSettings" format=3]' \
        '' \
        '[resource]' \
        "export/android/debug_keystore = \"${keystore_dir}/debug.keystore\"" \
        'export/android/debug_keystore_pass = "android"' \
        "export/android/java_sdk_path = \"${JAVA_HOME}\"" \
        "export/android/android_sdk_path = \"${ANDROID_SDK_ROOT}\"" \
        'export/android/shutdown_adb_on_exit = false' \
        > "/root/.config/godot/editor_settings-${GODOT_VERSION%.*}.tres"; \
    sdkmanager --version; \
    cargo ndk --version

# Throwaway debug keystore for Godot Android exports (see above). Release
# exports reuse the same key through these variables; supply a real
# release keystore through your own env/secrets before distributing a
# release APK.
ENV GODOT_ANDROID_KEYSTORE_DEBUG_PATH=/root/.local/share/godot/keystores/debug.keystore \
    GODOT_ANDROID_KEYSTORE_DEBUG_USER=androiddebugkey \
    GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD=android \
    GODOT_ANDROID_KEYSTORE_RELEASE_PATH=/root/.local/share/godot/keystores/debug.keystore \
    GODOT_ANDROID_KEYSTORE_RELEASE_USER=androiddebugkey \
    GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD=android

WORKDIR /workspace
CMD ["bash"]
