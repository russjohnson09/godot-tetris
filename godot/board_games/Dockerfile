# Build the final Android APK for the godot/board_games project:
# cross-compile its Rust GDExtensions (checkers_godot, chess_godot,
# firebase_auth_godot, klondike_godot, spider_godot, tripeaks_godot,
# golf_godot, plus the core
# crates they path-depend on and their chat_firebase /
# webrtc_firebase / secure_password_store dependencies) for Android and
# export the Godot project (godot/board_games/) to an APK, all
# inside one image — no host-side Godot/Rust/Android SDK required.
#
# This is self-contained (it replicates the environment of
# build-scripts/Dockerfile, scoped to this project) so that a plain
# `docker build` from the repository root produces the APK:
#
#   docker build -f godot/board_games/Dockerfile \
#     -t godot-board-games/android-apk .
#   docker run --rm -v "$PWD/out:/out" godot-board-games/android-apk
#   # -> ./out/Checkers.apk
#
# The build context must be the repository root (the "." above), not this
# directory: CheckersGodot.gdextension loads the Android library
# from res://../../rust/checkers/checkers_godot/target/..., so the image
# lays the sources out as /workspace/rust/... + /workspace/godot/board_games/
# to keep those relative paths valid. The repo-root .dockerignore keeps
# host-built target/ and .godot/ out of the context.
#
# Useful build args:
#   CARGO_PROFILE       debug (default) or release; selects the
#                       android.debug.arm64 vs android.release.arm64 entry
#                       in CheckersGodot.gdextension and the Godot
#                       --export-debug / --export-release flag.
#   ANDROID_ABI         Android ABI to build for (default arm64-v8a).
#                       ANDROID_TARGET must be its matching Rust target:
#                         arm64-v8a    -> aarch64-linux-android      (default)
#                         x86_64       -> x86_64-linux-android         emulator
#                       Only arm64-v8a is enabled in export_presets.cfg and
#                       declared in CheckersGodot.gdextension; enable
#                       another ABI in both files to ship it.
#   ANDROID_TARGET      Rust target triple matching ANDROID_ABI (above)
#   GODOT_VERSION       Godot "<major.minor.patch>" stable release
#                       (editor + matching export templates). Default
#                       4.7.2, matching config/features ("4.7") in
#                       godot/board_games/project.godot; keep in
#                       sync with build-scripts/Dockerfile.
#   RUST_TOOLCHAIN      rustup toolchain channel (default stable)
#   ANDROID_NDK_VERSION, ANDROID_BUILD_TOOLS_VERSION,
#   ANDROID_PLATFORM_VERSION
#                       Versions installed by sdkmanager; keep in sync
#                       with build-scripts/Dockerfile and
# versions mirror build-scripts/Dockerfile.
#
# Android-specific extension setup: the FirebaseAuth extension
# (rust/firebase/auth_godot, the shared sign-in node) stores the
# Firebase refresh token in the OS secure store
# (secure_password_store_core, Android Keystore-encrypted
# SharedPreferences), which needs an initialized ndk-context.
# Like godot_secure_password_store's Option A, the extension
# initializes it lazily from inside itself (src/android_context_init.rs
# in auth_godot, via JNI) — no Java/Kotlin plugin and no
# export-preset changes are needed, so the stock Godot Android
# export this image performs is still enough. If that init ever
# fails on-device the store calls degrade to errors and the app
# simply stays signed-out between launches.
#
# The APK is signed with a throwaway debug keystore generated in the
# image (reused for release exports via env vars, exactly like
# build-scripts/Dockerfile). Supply a real release keystore before
# distributing a release APK:
#   https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html

FROM ubuntu:24.04

ARG GODOT_VERSION=4.7.2
ARG RUST_TOOLCHAIN=stable
ARG CARGO_PROFILE=debug
ARG ANDROID_ABI=arm64-v8a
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
    PATH=/root/.cargo/bin:/usr/local/bin:/opt/android-sdk/cmdline-tools/latest/bin:/opt/android-sdk/platform-tools:/opt/android-sdk/build-tools/${ANDROID_BUILD_TOOLS_VERSION}:${PATH}

# System dependencies, in groups:
#   * base tools: curl/wget/git/unzip/... used by rustup, sdkmanager and
#     the Godot download below, plus python3 for misc build scripts;
#   * Rust/C toolchain: build-essential, pkg-config, clang/libclang
#     (for *-sys / bindgen crates);
#   * runtime libraries the Godot editor binary needs (X11/Wayland client
#     libs its display servers dlopen at startup — without libXcursor &
#     friends both the x11 and wayland drivers fail under Xvfb — plus
#     fontconfig, dbus, GL/EGL/Vulkan, ALSA/Pulse), and xvfb so editor runs
#     can use `xvfb-run` instead of a real display;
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

# Rust (stable by default) via rustup, plus the Android target triple for
# ANDROID_ABI. Fail early, with a readable message, if the ABI/target pair
# does not match (cargo-ndk would otherwise fail later with a linker error
# that is much harder to decode).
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

# Godot editor (official non-mono Linux build) + matching export templates.
#
# Do NOT use a distro/snap `godot` package here: the snap build is the
# *mono* editor and puts its templates under a snap-confined path, which
# is exactly the failure recorded in ANDROID_BUILD_ERRORS.MD. The
# templates are unzipped to the location a regular (non-snap) install
# looks, $HOME/.local/share/godot/export_templates/<version>.stable/,
# with all template platforms so any preset can be built. The binary runs
# as root by default in this image, so HOME=/root matches that path.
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

# Android SDK/NDK + cargo-ndk.
#
# sdkmanager itself needs a JDK, hence OpenJDK above. The packages and
# versions mirror build-scripts/Dockerfile and
# .github/workflows/build-extensions.yml
# (platform-tools, the exact build-tools/platform Godot's export validates,
# and the pinned NDK cargo-ndk points the Rust Android targets at).
# Licenses are accepted non-interactively so `sdkmanager` works in image
# builds and later scripted runs. Afterwards the headless editor is
# pointed at the JDK and SDK and given a throwaway debug keystore,
# mirroring the "Configure Godot editor Android settings" step of that
# workflow, so `godot --headless --export-debug Android ...` works out of
# the box.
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

# The extension crates and their path dependencies (checkers_core,
# checkers_network, network's chat_firebase / webrtc_firebase
# dependencies, firebase_auth_godot's chat_firebase /
# secure_password_store_core for the shared saved-session store,
# klondike_core, spider_solitaire_core, tripeaks_core and
# golf_core) plus the Godot project,
# laid out exactly
# as in the repository so the .gdextension's res://../../rust/...
# paths resolve. The repo-root .dockerignore keeps host-built
# target/ and .godot/ out of the context, so these are clean sources.
COPY rust/checkers/core ./rust/checkers/core
COPY rust/checkers/network ./rust/checkers/network
COPY rust/checkers/checkers_godot ./rust/checkers/checkers_godot
COPY rust/chess/core ./rust/chess/core
COPY rust/chess/chess_godot ./rust/chess/chess_godot
COPY rust/firebase/auth_godot ./rust/firebase/auth_godot
COPY rust/klondike/core ./rust/klondike/core
COPY rust/klondike/klondike_godot ./rust/klondike/klondike_godot
COPY rust/spider_solitaire/core ./rust/spider_solitaire/core
COPY rust/spider_godot ./rust/spider_godot
COPY rust/tripeaks/core ./rust/tripeaks/core
COPY rust/tripeaks/tripeaks_godot ./rust/tripeaks/tripeaks_godot
COPY rust/golf/core ./rust/golf/core
COPY rust/golf/golf_godot ./rust/golf/golf_godot
COPY rust/chat_firebase ./rust/chat_firebase
COPY rust/webrtc_firebase ./rust/webrtc_firebase
COPY rust/secure_password_store/core ./rust/secure_password_store/core
COPY godot/board_games ./godot/board_games

# Build the host (x86_64 Linux) extensions first: the editor running in
# this image resolves linux.debug.x86_64 in CheckersGodot.gdextension,
# ChessGodot.gdextension, FirebaseAuth.gdextension, KlondikeGodot.gdextension,
# SpiderGodot.gdextension, TripeaksGodot.gdextension and
# GolfGodot.gdextension,
# which point at target/debug/lib*.so. Without a
# host build there, the first editor scan (the --import below) fails with
# "Can't open dynamic library" (see ANDROID_BUILD_ERRORS.MD). The Android
# build overwrites that file afterwards; by export time the editor cannot
# dlopen the aarch64 library, but that message is non-fatal — Godot embeds
# the Android library in the APK and exits 0 (main.gd only reaches the
# extension via ClassDB at runtime).
#
# The --import runs under Xvfb (not --headless): in a bare container the
# headless editor aborts (SIGABRT) while loading the editor layout and
# instantiating the scene's extension node, whereas the same import under
# a virtual display succeeds — see "Container gotchas" in
# build-scripts/README.MD. --rendering-driver opengl3 / --audio-driver
# Dummy keep the editor off Vulkan and the container's missing sound card.
RUN set -eux; \
    profile_flag=""; \
    case "${CARGO_PROFILE}" in \
        debug) ;; \
        release) profile_flag="--release" ;; \
        *) echo "error: CARGO_PROFILE must be 'debug' or 'release', got '${CARGO_PROFILE}'" >&2; exit 1 ;; \
    esac; \
    for spec in \
        "rust/checkers/checkers_godot checkers_godot" \
        "rust/chess/chess_godot chess_godot" \
        "rust/firebase/auth_godot firebase_auth_godot" \
        "rust/klondike/klondike_godot klondike_godot" \
        "rust/spider_godot spider_godot" \
        "rust/tripeaks/tripeaks_godot tripeaks_godot" \
        "rust/golf/golf_godot golf_godot"; \
    do \
        dir="${spec% *}"; pkg="${spec#* }"; \
        cargo build \
            --manifest-path "${dir}/Cargo.toml" \
            -p "${pkg}" ${profile_flag}; \
        test -f "/workspace/${dir}/target/debug/lib${pkg}.so"; \
    done; \
    xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy \
        --import --path godot/board_games

# Cross-compile the extensions for Android. cargo-ndk writes to
# target/<target>/<profile>/lib<pkg>.so under each crate directory —
# exactly where the matching android.debug/release.arm64 entries in
# the .gdextension files point. Run from inside each crate directory:
# cargo-ndk resolves the workspace via `cargo metadata`
# in the current directory (there is no Cargo.toml at /workspace), unlike
# the host `cargo build --manifest-path` above which works from anywhere.
RUN set -eux; \
    profile_flag=""; \
    case "${CARGO_PROFILE}" in \
        debug) ;; \
        release) profile_flag="--release" ;; \
        *) echo "error: invalid CARGO_PROFILE" >&2; exit 1 ;; \
    esac; \
    for spec in \
        "rust/checkers/checkers_godot checkers_godot" \
        "rust/chess/chess_godot chess_godot" \
        "rust/firebase/auth_godot firebase_auth_godot" \
        "rust/klondike/klondike_godot klondike_godot" \
        "rust/spider_godot spider_godot" \
        "rust/tripeaks/tripeaks_godot tripeaks_godot" \
        "rust/golf/golf_godot golf_godot"; \
    do \
        dir="${spec% *}"; pkg="${spec#* }"; \
        (cd "${dir}" && cargo ndk -t "${ANDROID_ABI}" build \
            -p "${pkg}" ${profile_flag}); \
        built="/workspace/${dir}/target/${ANDROID_TARGET}/${CARGO_PROFILE}/lib${pkg}.so"; \
        test -f "${built}"; \
        file "${built}"; \
    done

# Export the APK with the editor using the "Android" preset from
# godot/board_games/export_presets.cfg (see that file for the
# target path build/Checkers.apk). The target directory must
# exist first. Run from inside the project directory so the relative
# output path lands at godot/board_games/build/, matching
# OUTPUT_APK below. CARGO_PROFILE selects --export-debug vs
# --export-release, matching the android.debug/release.arm64 entry read
# above. As with the import, run under Xvfb rather than --headless (see
# the comment on the import step above).
RUN set -eux; \
    export_flag="--export-debug"; \
    if [ "${CARGO_PROFILE}" = "release" ]; then \
        export_flag="--export-release"; \
    fi; \
    mkdir -p godot/board_games/build; \
    cd godot/board_games; \
    xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy \
        "${export_flag}" Android "build/Checkers.apk"; \
    ls -lh "build/Checkers.apk"

# Running the image copies the APK to the mounted /out directory (create
# it on the host first, e.g. `mkdir out`), e.g.:
#   docker run --rm -v "$PWD/out:/out" godot-board-games/android-apk
ENV OUTPUT_APK="/workspace/godot/board_games/build/Checkers.apk"
VOLUME ["/out"]
ENTRYPOINT ["/bin/sh", "-c", "mkdir -p /out && cp \"$OUTPUT_APK\" \"/out/Checkers.apk\" && ls -lh \"/out/Checkers.apk\""]
