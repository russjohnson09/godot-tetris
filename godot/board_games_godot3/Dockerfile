# Build the Android APK for the godot/board_games_godot3 project:
# cross-compile its seven Godot 3 GDNative crates
# (checkers_godot3, firebase_auth_godot3, klondike_godot3,
# spider_godot3, chess_godot3, tripeaks_godot3, golf_godot3) for
# Android and export the Godot 3.6 project to an APK, all inside one
# image -- no host-side Godot/Rust/Android SDK required.
#
# This is the Godot 3 sibling of godot/board_games/Dockerfile and
# mirrors the .github/workflows/build-board-games-godot3-android.yml
# leg, so a plain `docker build` from the repository root produces the
# APK:
#
#   docker build -f godot/board_games_godot3/Dockerfile \
#     -t godot-board-games-godot3/android-apk .
#   docker run --rm -v "$PWD/out:/out" godot-board-games-godot3/android-apk
#   # -> ./out/BoardGamesGodot3.apk
#
# The build context must be the repository root (the "." above), not
# this directory: every godot/<name>_godot3/rust/Cargo.toml path-
# depends on ../../../rust/{vendor,checkers,klondike,spider_solitaire,
# chess,tripeaks,golf,chat_firebase,secure_password_store}, so the
# image lays the sources out as /workspace/rust/... +
# /workspace/godot/board_games_godot3/ to keep those relative paths
# valid. The repo-root .dockerignore keeps host-built target/ and
# .godot/ out of the context.
#
# The GDNative crates patch gdnative-core/gdnative-sys to
# rust/vendor/ and build with --no-default-features (the vendored
# gdnative_api.json -- no Godot 3 binary needed to regenerate it).
# CARGO_BUILD_WARNINGS=warn mirrors the workflows: the vendored
# gdnative-sys build script emits a non_local_definitions warning that
# setup-rust-toolchain would otherwise deny.
#
# Useful build args:
#   CARGO_PROFILE       debug (default) or release; selects the cargo
#                       profile for the .so builds and the Godot
#                       --export-debug / --export-release flag.
#   ANDROID_ABI         Android ABI to build for (default arm64-v8a).
#                       ANDROID_TARGET must be its matching Rust target:
#                         arm64-v8a    -> aarch64-linux-android      (default)
#                         x86_64       -> x86_64-linux-android
#                       Only arm64-v8a is enabled in export_presets.cfg
#                       and declared in the *.gdnlib files; enable
#                       another ABI in both files to ship it.
#   ANDROID_TARGET      Rust target triple matching ANDROID_ABI (above)
#   GODOT_VERSION       Godot "<major.minor.patch>" stable release
#                       (editor + matching export templates). Default
#                       3.6, matching the project's config/features and
#                       the CI workflows. Godot 3.x release assets use
#                       x11.64 names and templates/ paths -- handled
#                       here, as in .github/actions/setup-godot.
#   RUST_TOOLCHAIN      rustup toolchain channel (default stable)
#   ANDROID_NDK_VERSION, ANDROID_BUILD_TOOLS_VERSION,
#   ANDROID_PLATFORM_VERSION
#                       Versions installed by sdkmanager. The vendored
#                       gdnative-sys build script reads
#                       ANDROID_NDK_VERSION to pick the NDK (it picks
#                       the newest installed when unset, which on this
#                       image is the one we install, so this is belt and
#                       braces).

FROM ubuntu:24.04

ARG GODOT_VERSION=3.6
ARG RUST_TOOLCHAIN=stable
ARG CARGO_PROFILE=debug
ARG ANDROID_ABI=arm64-v8a
# Android versionCode stamped into the generated export preset (bumped
# per CI run so repeat APKs update-install over each other); default 3.
ARG APK_VERSION_CODE=3
ARG ANDROID_TARGET=aarch64-linux-android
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
    ANDROID_NDK_VERSION=${ANDROID_NDK_VERSION} \
    CARGO_BUILD_WARNINGS=warn \
    PATH=/root/.cargo/bin:/usr/local/bin:/opt/android-sdk/cmdline-tools/latest/bin:/opt/android-sdk/platform-tools:/opt/android-sdk/build-tools/${ANDROID_BUILD_TOOLS_VERSION}:${PATH}

# System dependencies, in groups:
#   * base tools: curl/wget/git/unzip/... used by rustup, sdkmanager and
#     the Godot download below, plus python3 for misc build scripts;
#   * Rust/C toolchain: build-essential, pkg-config, clang/libclang
#     (bindgen needs libclang for gdnative-sys);
#   * runtime libraries the Godot editor binary needs (X11/Wayland client
#     libs its display servers dlopen at startup, fontconfig, dbus,
#     GL/EGL/Vulkan, ALSA/Pulse), and xvfb so editor runs can use
#     `xvfb-run` instead of a real display;
#   * OpenJDK (required by sdkmanager and by Godot's Android export).
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
        ca-certificates curl wget git file unzip zip xz-utils tar gzip \
        perl procps python3 \
        build-essential pkg-config clang libclang-dev \
        libxkbcommon0 libfontconfig1 libdbus-1-3 \
        libx11-6 libxext6 libxrandr2 libxcursor1 libxfixes3 libxi6 libxinerama1 \
        libwayland-client0 libwayland-cursor0 libwayland-egl1 libwayland-server0 \
        libgl1 libegl1 libvulkan1 libasound2t64 libpulse0 libudev1 \
        fonts-dejavu-core xvfb \
        "openjdk-${JAVA_VERSION}-jdk-headless" \
 && rm -rf /var/lib/apt/lists/*

# Rust (stable by default) via rustup, plus the Android target triple
# for ANDROID_ABI. Fail early, with a readable message, if the ABI/target
# pair does not match.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path \
            --default-toolchain "${RUST_TOOLCHAIN}" \
            --profile minimal \
 && rustup target add "${ANDROID_TARGET}" \
 && case "${ANDROID_ABI}" in \
        arm64-v8a)   expected=aarch64-linux-android ;; \
        armeabi-v7a) expected=armv7-linux-androideabi ;; \
        x86_64)      expected=x86_64-linux-android ;; \
        x86)         expected=i686-linux-android ;; \
        *) echo "error: unknown ANDROID_ABI='${ANDROID_ABI}'" >&2; exit 1 ;; \
    esac \
 && if [ "${expected}" != "${ANDROID_TARGET}" ]; then \
        echo "error: ABI/target mismatch" >&2; exit 1; \
    fi \
 && cargo --version && rustc --version

# Godot 3.6 editor (official non-mono Linux build) + matching export
# templates. Godot 3.x names the Linux editor zip "x11.64" and installs
# templates under ~/.local/share/godot/templates/<version>.stable (not
# export_templates/ like Godot 4). All template platforms are installed
# so any preset can be built. The binary runs as root by default in this
# image, so HOME=/root matches that path.
RUN set -eux; \
    base_url="https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}-stable"; \
    tmp_dir="$(mktemp -d)"; \
    curl -fL -o "${tmp_dir}/godot.zip" \
        "${base_url}/Godot_v${GODOT_VERSION}-stable_x11.64.zip"; \
    unzip -q "${tmp_dir}/godot.zip" -d "${tmp_dir}/godot"; \
    install -D -m 0755 \
        "${tmp_dir}/godot/Godot_v${GODOT_VERSION}-stable_x11.64" \
        /usr/local/bin/godot; \
    curl -fL -o "${tmp_dir}/templates.tpz" \
        "${base_url}/Godot_v${GODOT_VERSION}-stable_export_templates.tpz"; \
    templates_dir="/root/.local/share/godot/templates/${GODOT_VERSION}.stable"; \
    mkdir -p "${templates_dir}"; \
    unzip -q "${tmp_dir}/templates.tpz" -d "${tmp_dir}/templates"; \
    cp -r "${tmp_dir}/templates/templates/." "${templates_dir}/"; \
    test -f "${templates_dir}/android_debug.apk"; \
    test -f "${templates_dir}/android_release.apk"; \
    test -f "${templates_dir}/linux_x11_64_debug"; \
    rm -rf "${tmp_dir}"; \
    godot --version

# Android SDK/NDK + cargo-ndk (mirrors build-scripts/Dockerfile and the
# android CI leg). Licenses accepted non-interactively. The headless
# editor is pointed at the JDK and SDK and given a throwaway debug
# keystore so `godot --export-debug Android ...` works out of the box.
ENV ANDROID_NDK_HOME=/opt/android-sdk/ndk/${ANDROID_NDK_VERSION}
RUN set -eux; \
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
        '[gd_resource type="EditorSettings" format=2]' \
        '' \
        '[resource]' \
        "export/android/debug_keystore = \"${keystore_dir}/debug.keystore\"" \
        'export/android/debug_keystore_user = "androiddebugkey"' \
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

# The seven godot3 crates plus the shared Rust crates and vendored
# gdnative they path-depend on (see the crate Cargo.tomls), laid out
# exactly as in the repository so the ../../../rust/... paths resolve.
# Every godot/<name>_godot3/rust depends on rust/vendor/{gdnative-core,
# gdnative-sys} (patched copies; see rust/vendor/README.md), and each
# shared core/network crate is a member of its parent workspace, so the
# parent dirs are copied whole below (the .dockerignore keeps **/target
# out of the context). The repo-root .dockerignore also keeps host-built
# target/ and .godot/ out, so these are clean sources.
COPY rust/vendor ./rust/vendor
# The godot3 crates path-depend on shared Rust crates that are members
# of their parent workspaces (rust/checkers, rust/secure_password_store,
# rust/klondike, rust/spider_solitaire, rust/chess, rust/tripeaks,
# rust/golf, rust/chat_firebase). Copy each whole parent dir so the
# [workspace] root and every member resolve (mirroring
# godot/board_games/Dockerfile); the .dockerignore keeps **/target out
# of the context.
COPY rust/checkers ./rust/checkers
COPY rust/chat_firebase ./rust/chat_firebase
# checkers_network uses the shared p2p_transport standalone workspace,
# which in turn needs webrtc_firebase (and chat_firebase above).
COPY rust/p2p_transport ./rust/p2p_transport
COPY rust/webrtc_firebase ./rust/webrtc_firebase
COPY rust/secure_password_store ./rust/secure_password_store
COPY rust/klondike ./rust/klondike
COPY rust/spider_solitaire ./rust/spider_solitaire
COPY rust/chess ./rust/chess
COPY rust/tripeaks ./rust/tripeaks
COPY rust/golf ./rust/golf
COPY godot/checkers_godot3 ./godot/checkers_godot3
COPY godot/firebase_auth_godot3 ./godot/firebase_auth_godot3
COPY godot/klondike_godot3 ./godot/klondike_godot3
COPY godot/spider_godot3 ./godot/spider_godot3
COPY godot/chess_godot3 ./godot/chess_godot3
COPY godot/tripeaks_godot3 ./godot/tripeaks_godot3
COPY godot/golf_godot3 ./godot/golf_godot3
COPY godot/board_games_godot3 ./godot/board_games_godot3

# Build the host (x86_64 Linux) GDNative crates first and stage them
# into godot/board_games_godot3/bin/ where the *.gdnlib X11.64 entries
# point. The editor running in this image resolves X11.64 at import
# time; without a host build the first editor scan fails with "Can't
# open dynamic library". The crates build with --no-default-features
# against the vendored gdnative API JSON (no Godot binary needed).
#
# The import runs under Xvfb (not --headless): in a bare container the
# headless editor aborts (SIGABRT) while loading the editor layout and
# instantiating the scene's extension node, whereas the same import
# under a virtual display succeeds -- see "Container gotchas" in
# build-scripts/README.MD. Godot 3 has no --import flag; --editor --quit
# performs the import scan.
#
# BuildKit cache mounts keep the cargo registry and each crate's
# target/ between builds, so reruns (e.g. after a project.godot tweak)
# only recompile what changed instead of all seven crates' shared
# dependency tree (~6 min each run otherwise).
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/workspace/godot/checkers_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/firebase_auth_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/klondike_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/spider_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/chess_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/tripeaks_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/golf_godot3/rust/target \
    set -eux; \
    profile_flag=""; \
    case "${CARGO_PROFILE}" in \
        debug) ;; \
        release) profile_flag="--release" ;; \
        *) echo "error: CARGO_PROFILE must be 'debug' or 'release', got '${CARGO_PROFILE}'" >&2; exit 1 ;; \
    esac; \
    for name in checkers firebase_auth klondike spider chess tripeaks golf; \
    do \
        dir="godot/${name}_godot3/rust"; pkg="${name}_godot3"; \
        cargo build \
            --manifest-path "${dir}/Cargo.toml" \
            -p "${pkg}" ${profile_flag} --no-default-features; \
        test -f "${dir}/target/debug/lib${pkg}.so"; \
        mkdir -p godot/board_games_godot3/bin; \
        cp "${dir}/target/debug/lib${pkg}.so" \
            "godot/board_games_godot3/bin/lib${pkg}.so"; \
    done; \
    xvfb-run -a godot --audio-driver Dummy --video-driver GLES2 \
        --editor --quit --path godot/board_games_godot3

# Cross-compile the crates for Android with cargo-ndk (writes
# target/<target>/<profile>/lib<pkg>.so under each crate dir) and stage
# them into godot/board_games_godot3/bin/android/, where the *.gdnlib
# Android.64 entries point. This is a separate path from the host
# X11.64 lib so the editor's import (which already ran above) and the
# APK bundling each see the right architecture. ANDROID_NDK_VERSION is
# set (ENV above) because the vendored gdnative-sys build script picks
# the newest installed NDK when unset.
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/workspace/godot/checkers_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/firebase_auth_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/klondike_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/spider_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/chess_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/tripeaks_godot3/rust/target \
    --mount=type=cache,target=/workspace/godot/golf_godot3/rust/target \
    set -eux; \
    profile_flag=""; \
    case "${CARGO_PROFILE}" in \
        debug) ;; \
        release) profile_flag="--release" ;; \
        *) echo "error: invalid CARGO_PROFILE" >&2; exit 1 ;; \
    esac; \
    for name in checkers firebase_auth klondike spider chess tripeaks golf; \
    do \
        dir="godot/${name}_godot3/rust"; pkg="${name}_godot3"; \
        (cd "${dir}" && cargo ndk -t "${ANDROID_ABI}" build \
            -p "${pkg}" ${profile_flag} --no-default-features); \
        built="${dir}/target/${ANDROID_TARGET}/${CARGO_PROFILE}/lib${pkg}.so"; \
        test -f "${built}"; \
        file "${built}"; \
        mkdir -p godot/board_games_godot3/bin/android; \
        cp "${built}" "godot/board_games_godot3/bin/android/lib${pkg}.so"; \
    done

# Export the APK with the editor using the "Android" preset from
# godot/board_games_godot3/export_presets.cfg (see that file for the
# target path build/BoardGamesGodot3.apk). The target directory must
# exist first. Run from inside the project directory so the relative
# output path lands at godot/board_games_godot3/build/, matching
# OUTPUT_APK below. CARGO_PROFILE selects --export-debug vs
# --export-release. As with the import, run under Xvfb rather than
# --headless (see the comment on the import step above).
RUN set -eux; \
    export_flag="--export-debug"; \
    if [ "${CARGO_PROFILE}" = "release" ]; then \
        export_flag="--export-release"; \
    fi; \
    # export_presets.cfg is gitignored (Godot 3.x stores Android
    # keystore credentials there); generate the secret-free preset with
    # the per-run versionCode (defaults to 3). Run from inside the
    # project dir (WORKDIR is /workspace) so the script's relative
    # tools/ path and its own cd "$(dirname "$0")/.." resolve; invoked
    # via `sh` so the executable bit does not matter.
    cd godot/board_games_godot3; \
    APK_VERSION_CODE="${APK_VERSION_CODE}" sh ./tools/gen_export_presets.sh; \
    mkdir -p build; \
    xvfb-run -a godot --audio-driver Dummy --video-driver GLES2 \
        "${export_flag}" Android "build/BoardGamesGodot3.apk"; \
    ls -lh "build/BoardGamesGodot3.apk"

# Running the image copies the APK to the mounted /out directory (create
# it on the host first, e.g. `mkdir out`), e.g.:
#   docker run --rm -v "$PWD/out:/out" godot-board-games-godot3/android-apk
ENV OUTPUT_APK="/workspace/godot/board_games_godot3/build/BoardGamesGodot3.apk"
VOLUME ["/out"]
ENTRYPOINT ["/bin/sh", "-c", "mkdir -p /out && cp \"$OUTPUT_APK\" \"/out/BoardGamesGodot3.apk\" && ls -lh \"/out/BoardGamesGodot3.apk\""]