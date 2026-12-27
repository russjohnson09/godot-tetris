# Build the FINAL runnable TriPeaks game for the Raspberry Pi: a self-
# contained Linux arm64 executable (Godot export template + embedded PCK
# with scenes/scripts/assets) plus the GDExtension shared library it needs
# at runtime. After this, the Pi needs neither a Godot install nor a Rust
# build: copy the two output files over and run them.
#
# Why this exists: the Pi (904 MiB RAM, Debian 13 trixie) OOM-kills rustc
# while compiling the `godot-core` gdext bindings crate (~2 GB peak), so
# the extension must be cross-compiled on a bigger machine — and the Godot
# export must happen on that machine too, since the Pi has no export
# templates and no RAM to spare. Run this image on a machine with >= 8 GB
# RAM (a container on the Pi itself shares its RAM and still OOMs).
#
# Two stages:
#   1. "extension" cross-compiles libtripeaks_godot.so twice:
#      - x86_64 debug: loaded by the Godot EDITOR inside this image during
#        the `--import` step (the editor resolves linux.debug.x86_64);
#      - aarch64 release: the linux.release.arm64 entry the exported game
#        loads. Built with Ubuntu 24.04's aarch64 glibc sysroot (2.39),
#        verified <= 2.41 so it runs on the Pi's trixie glibc.
#   2. "export" downloads the Godot 4.8 editor + Linux export templates,
#      imports the project under Xvfb, exports the "Linux ARM64" preset
#      (export_presets.cfg, embedded PCK -> single binary), and verifies
#      the artifacts.
#
# Runtime layout on the Pi — TWO files, side by side:
#   tripeaks-godot4         the exported game (engine + embedded PCK)
#   libtripeaks_godot.so    the GDExtension library
# The engine does NOT dlopen the .so from inside the PCK on Linux
# (OS_Unix::open_dynamic_library in Godot 4.8 only dlopens real files);
# instead it falls back to <exe_dir>/<basename of the library path>, so
# the library must sit NEXT TO the executable with the exact filename the
# .gdextension uses. The Dockerfile patches TripeaksGodot.gdextension to
# res://lib/libtripeaks_godot.so (in-project, so the export packs it
# reliably) and ships that filename as the sibling.
#
# Build and run (from the repository root; the root .dockerignore keeps
# host-built target/ and .godot/ out of the context):
#
#   docker build -f godot/tripeaks_godot4/Dockerfile \
#       -t tripeaks-godot4/export:builder .
#   mkdir -p out
#   docker run --rm -v "$PWD/out:/out" tripeaks-godot4/export:builder
#   # -> out/tripeaks-godot4, out/libtripeaks_godot.so
#
# Copy to the Pi and run:
#
#   scp out/tripeaks-godot4 out/libtripeaks_godot.so \
#       pi@<host>:godot/tripeaks_godot4/
#   # on the Pi:
#   ./run_exported.sh            # or run_exported_logged.sh directly
#
# Notes for the exported binary (vs the editor run.sh workflow):
#   * It ABORTS on --path: standard export templates are compiled with
#     disable_path_overrides, so run_exported_logged.sh omits it.
#   * override.cfg IS read from next to the executable (the main-pack
#     location). Two settings matter there: run/flush_stdout_on_print=true
#     (release templates buffer stdout, so --print-fps would never reach
#     the log otherwise — run_exported.sh writes it unconditionally) and
#     run/low_processor_mode=false (TRIPEAKS_CONTINUOUS_RENDERING, so
#     --print-fps logs every frame).
#   * --print-fps and the perf harness (pi/perf_monitor.py) work exactly
#     as with the editor; FPS numbers will differ (release template, no
#     editor overhead).
#
# Useful build args:
#   RUST_TOOLCHAIN  rustup channel (default stable, matching
#                   rust/rust-toolchain.toml).
#   GODOT_VERSION   Godot "<major.minor>" stable release (default 4.8,
#                   matching config/features "4.8" in project.godot and
#                   the Pi's godot binary). Keep in sync with
#                   build-scripts/Dockerfile when bumping.

# ---------------------------------------------------------------------------
# Stage 1: cross-compile the GDExtension.
# ---------------------------------------------------------------------------
FROM ubuntu:24.04 AS extension

ARG RUST_TOOLCHAIN=stable

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=Etc/UTC \
    CARGO_HOME=/root/.cargo \
    RUSTUP_HOME=/root/.rustup \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    PATH=/root/.cargo/bin:/usr/local/bin:${PATH}

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
        ca-certificates curl file binutils \
        build-essential pkg-config \
        gcc-aarch64-linux-gnu libc6-dev-arm64-cross \
 && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path \
            --default-toolchain "${RUST_TOOLCHAIN}" \
            --profile minimal \
 && rustup target add aarch64-unknown-linux-gnu \
 && cargo --version && rustc --version

WORKDIR /workspace

# The whole tripeaks Rust tree, not just the two crates: tripeaks_core
# inherits [workspace.lints] from the workspace root rust/tripeaks/Cargo.toml
# (members app + core; tripeaks_godot is `exclude`d and is its own
# single-member workspace with its own committed Cargo.lock, honored via
# --locked), so the root manifest and every listed member must be present
# for cargo to resolve it. The repo-root .dockerignore keeps host-built
# target/ and .godot/ out of the context.
COPY rust/tripeaks ./rust/tripeaks

# x86_64 debug: for the editor's --import inside this image (the editor
# resolves linux.debug.x86_64 in TripeaksGodot.gdextension).
RUN set -eux; \
    cd rust/tripeaks/tripeaks_godot; \
    cargo build --locked -p tripeaks_godot; \
    test -f target/debug/libtripeaks_godot.so; \
    file target/debug/libtripeaks_godot.so

# aarch64 release: the library the exported game loads on the Pi.
# glibc guard: max GLIBC_ symbol version must be <= 2.41 (Pi's trixie).
RUN set -eux; \
    cd rust/tripeaks/tripeaks_godot; \
    cargo build --locked -p tripeaks_godot --release --target aarch64-unknown-linux-gnu; \
    built=target/aarch64-unknown-linux-gnu/release/libtripeaks_godot.so; \
    test -f "${built}"; \
    file "${built}"; \
    max_glibc="$(objdump -T "${built}" | grep -oE 'GLIBC_[0-9]+\.[0-9]+' | sort -V | tail -n1)"; \
    test -n "${max_glibc}"; \
    echo "max GLIBC symbol version: ${max_glibc} (Pi glibc: 2.41)"; \
    max_ver="${max_glibc#GLIBC_}"; \
    if [ "$(printf '2.41\n%s\n' "${max_ver}" | sort -V | head -n1)" != "${max_ver}" ]; then \
        echo "error: built against glibc ${max_ver} > 2.41 (the Pi's Debian trixie); use an older base image" >&2; \
        exit 1; \
    fi

# ---------------------------------------------------------------------------
# Stage 2: export the game with the Godot editor.
# ---------------------------------------------------------------------------
FROM ubuntu:24.04 AS export

ARG GODOT_VERSION=4.8

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=Etc/UTC

# Editor runtime deps (X11/Wayland client libs the display servers dlopen,
# GL/EGL/Vulkan, ALSA/Pulse, fonts) + xvfb (the editor aborts headless when
# instantiating the extension node; the repo's other Dockerfiles import and
# export under Xvfb for the same reason).
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
        ca-certificates curl wget git file binutils unzip zip xz-utils tar gzip \
        perl procps python3 \
        libxkbcommon0 libfontconfig1 libdbus-1-3 \
        libx11-6 libxext6 libxrandr2 libxcursor1 libxfixes3 libxi6 libxinerama1 \
        libwayland-client0 libwayland-cursor0 libwayland-egl1 libwayland-server0 \
        libgl1 libegl1 libvulkan1 libasound2t64 libpulse0 libudev1 \
        fonts-dejavu-core xvfb xauth \
 && rm -rf /var/lib/apt/lists/*

# Godot editor (host-native: x86_64 on amd64 hosts, arm64 on arm64 hosts)
# + export templates. The templates dir name uses "<major>.<minor>.stable";
# the tpz holds the linux_debug/release.arm64 templates we export with.
RUN set -eux; \
    base_url="https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}-stable"; \
    host_arch="$(dpkg --print-architecture)"; \
    case "${host_arch}" in \
        amd64) editor_arch="x86_64" ;; \
        arm64) editor_arch="arm64" ;; \
        *) echo "error: unsupported host arch ${host_arch}" >&2; exit 1 ;; \
    esac; \
    tmp_dir="$(mktemp -d)"; \
    curl -fL -o "${tmp_dir}/godot.zip" \
        "${base_url}/Godot_v${GODOT_VERSION}-stable_linux.${editor_arch}.zip"; \
    unzip -q "${tmp_dir}/godot.zip" -d "${tmp_dir}/godot"; \
    install -D -m 0755 \
        "${tmp_dir}/godot/Godot_v${GODOT_VERSION}-stable_linux.${editor_arch}" \
        /usr/local/bin/godot; \
    curl -fL -o "${tmp_dir}/templates.tpz" \
        "${base_url}/Godot_v${GODOT_VERSION}-stable_export_templates.tpz"; \
    templates_dir="/root/.local/share/godot/export_templates/${GODOT_VERSION}.stable"; \
    mkdir -p "${templates_dir}"; \
    unzip -q "${tmp_dir}/templates.tpz" -d "${tmp_dir}/templates"; \
    cp -r "${tmp_dir}/templates/templates/." "${templates_dir}/"; \
    test -f "${templates_dir}/linux_debug.arm64"; \
    test -f "${templates_dir}/linux_release.arm64"; \
    rm -rf "${tmp_dir}"; \
    godot --version

WORKDIR /workspace

# The Godot project. The repo-root .dockerignore keeps host-built .godot/
# out of the context, so this is a clean import.
COPY godot/tripeaks_godot4 ./godot/tripeaks_godot4

# Stage the x86_64 debug extension where the editor will load it, and point
# TripeaksGodot.gdextension at res://lib/libtripeaks_godot.so (the original
# res://../../rust/... paths escape the project; in-project paths export
# reliably and the runtime looks up <exe_dir>/libtripeaks_godot.so by
# filename anyway).
COPY --from=extension \
    /workspace/rust/tripeaks/tripeaks_godot/target/debug/libtripeaks_godot.so \
    ./godot/tripeaks_godot4/lib/libtripeaks_godot.so

RUN set -eux; \
    cd godot/tripeaks_godot4; \
    sed -i 's|res://../../rust/tripeaks/tripeaks_godot/target/debug/libtripeaks_godot.so|res://lib/libtripeaks_godot.so|g;s|res://../../rust/tripeaks/tripeaks_godot/target/release/libtripeaks_godot.so|res://lib/libtripeaks_godot.so|g' TripeaksGodot.gdextension; \
    grep -c 'res://lib/libtripeaks_godot.so' TripeaksGodot.gdextension; \
    xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy \
        --import --path .

# Export while the x86_64 debug library is still in place: the editor
# dlopens GDExtensions at startup and instantiates main.tscn during export
# (the scene packs a TriPeaksCore node), so it needs a loadable library —
# the arm64 one cannot dlopen in the x86_64 editor. The exported game's
# .gdextension references res://lib/libtripeaks_godot.so, but the Linux
# runtime ignores any PCK copy and loads <exe_dir>/libtripeaks_godot.so
# instead, so the library packed here is irrelevant; the sibling file we
# ship (swapped in below) is what the Pi uses.
RUN set -eux; \
    cd godot/tripeaks_godot4; \
    mkdir -p build; \
    xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy \
        --export-release "Linux ARM64" "build/tripeaks-godot4"; \
    test -s build/tripeaks-godot4; \
    file build/tripeaks-godot4 | grep -q 'ARM aarch64' && echo "exported binary: ARM aarch64"; \
    strings build/tripeaks-godot4 | grep -q 'TripeaksGodot.gdextension' && echo "PCK embeds TripeaksGodot.gdextension" || echo "warning: TripeaksGodot.gdextension not found in binary strings (check PCK)"

# Swap in the arm64 release library for shipping (after export, see above).
COPY --from=extension \
    /workspace/rust/tripeaks/tripeaks_godot/target/aarch64-unknown-linux-gnu/release/libtripeaks_godot.so \
    ./godot/tripeaks_godot4/lib/libtripeaks_godot.so

RUN set -eux; \
    file godot/tripeaks_godot4/lib/libtripeaks_godot.so | grep -q 'ARM aarch64' && echo "shipped library: ARM aarch64"

# Running the image copies the exported game and its GDExtension library
# to the mounted /out directory (create it on the host first):
#   mkdir -p out && docker run --rm -v "$PWD/out:/out" tripeaks-godot4/export:builder
# Keep both files together on the Pi: the library MUST sit next to the
# executable (see header notes on the loader fallback).
ENV OUTPUT_BIN=/workspace/godot/tripeaks_godot4/build/tripeaks-godot4 \
    OUTPUT_SO=/workspace/godot/tripeaks_godot4/lib/libtripeaks_godot.so
VOLUME ["/out"]
ENTRYPOINT ["/bin/sh", "-c", "mkdir -p /out && cp \"$OUTPUT_BIN\" /out/tripeaks-godot4 && cp \"$OUTPUT_SO\" /out/libtripeaks_godot.so && file /out/tripeaks-godot4 /out/libtripeaks_godot.so && ls -lh /out/tripeaks-godot4 /out/libtripeaks_godot.so"]