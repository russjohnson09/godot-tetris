# Build the TriPeaks GDExtension shared library (libtripeaks_godot.so) for
# Linux aarch64 — i.e. for this repository's Raspberry Pi — from any host
# architecture, without needing Rust, a cross toolchain, or the Godot
# editor installed on the host.
#
# Why this image exists: the Pi (904 MiB RAM, Debian 13 trixie) OOM-kills
# rustc while compiling the `godot-core` gdext bindings crate (~2 GB peak
# RAM; even debuginfo=0 is not enough). Building the .so on a machine with
# more RAM sidesteps that. A container on the Pi itself does NOT help (it
# shares the Pi's RAM) — run this image on a build machine with >= 4 GB
# RAM, then copy just the produced .so back to the Pi (see "Staging on the
# Pi" below).
#
# For the full game (exported Linux arm64 binary with the extension packed
# alongside it) instead of just the library, use
# godot/tripeaks_godot4/Dockerfile — it reuses this build plus the Godot
# export, and its /out is all you need to copy to the Pi.
#
# The repo's other extension Dockerfiles (e.g.
# rust/example_godot_extension/Dockerfile.android, build-scripts/Dockerfile)
# cross-compile for Android (bionic libc). The Pi runs glibc, so this image
# instead cross-compiles to aarch64-unknown-linux-gnu with Ubuntu's aarch64
# glibc cross toolchain:
#   * ubuntu:24.04's cross sysroot emits glibc 2.39 symbols — safe on the
#     Pi's 2.41, since a binary built against a NEWER glibc than the Pi's
#     would not load. The build step below guards this.
#   * pure Rust cross-compile: gcc-aarch64-linux-gnu is only the linker;
#     gdext 0.5.x generates its Godot bindings from the bundled API JSON,
#     so no Godot headers/editor are needed to build the .so.
#
# Build and run (from the repository root, so the root .dockerignore keeps
# host-built target/ and .godot/ out of the context):
#
#   docker build -f rust/tripeaks/tripeaks_godot/Dockerfile \
#       -t tripeaks-godot/extension:builder .
#   mkdir -p out
#   docker run --rm -v "$PWD/out:/out" tripeaks-godot/extension:builder
#   # -> out/libtripeaks_godot.so   (ELF 64-bit ARM aarch64, glibc <= 2.41)
#
# Staging on the Pi (CARGO_PROFILE=debug, the default): the Godot editor
# loads the linux.debug.arm64 entry in TripeaksGodot.gdextension, which
# resolves res://../../rust/tripeaks/tripeaks_godot/target/debug/libtripeaks_godot.so:
#
#   mkdir -p rust/tripeaks/tripeaks_godot/target/debug
#   scp out/libtripeaks_godot.so \
#       pi@<host>:rust/tripeaks/tripeaks_godot/target/debug/
#
# ... then launch Godot directly (NOT ./run.sh: it re-runs `cargo build`
# on the Pi, whose rustc fingerprint differs from the image's, triggering
# a godot-core rebuild — and the OOM again).
#
# Useful build args:
#   CARGO_PROFILE   debug (default) or release. The editor resolves the
#                   linux.debug.arm64 .gdextension entry, so debug is what
#                   godot/tripeaks_godot4 uses; release lands at
#                   target/release/ for exported builds.
#   RUST_TOOLCHAIN  rustup toolchain channel (default stable, matching
#                   rust/rust-toolchain.toml).

FROM ubuntu:24.04

ARG RUST_TOOLCHAIN=stable
ARG CARGO_PROFILE=debug

ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=Etc/UTC \
    CARGO_HOME=/root/.cargo \
    RUSTUP_HOME=/root/.rustup \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    PATH=/root/.cargo/bin:/usr/local/bin:${PATH}

# Base tools (rustup download, sanity checks) plus the aarch64 glibc cross
# linker/sysroot. build-essential/pkg-config follow the repo's other
# extension images in case a dependency's build script needs a C compiler;
# binutils' objdump backs the glibc-version guard in the build step below.
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
        ca-certificates curl file binutils \
        build-essential pkg-config \
        gcc-aarch64-linux-gnu libc6-dev-arm64-cross \
 && rm -rf /var/lib/apt/lists/*

# Rust (stable by default) plus the aarch64 Linux target. The crate's
# Cargo.toml uses edition 2024 (needs rustc >= 1.85); any current stable
# satisfies that — the Pi runs the same channel.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path \
            --default-toolchain "${RUST_TOOLCHAIN}" \
            --profile minimal \
 && rustup target add aarch64-unknown-linux-gnu \
 && cargo --version && rustc --version

WORKDIR /workspace

# The whole tripeaks Rust tree, not just the two crates: tripeaks_core
# inherits [workspace.lints] from the workspace root rust/tripeaks/Cargo.toml
# (members app + core; tripeaks_godot is `exclude`d and is this crate's own
# single-member workspace with its own committed Cargo.lock, honored via
# --locked), so the root manifest and every listed member must be present
# for cargo to resolve it. The repo-root .dockerignore keeps host-built
# target/ out of the context, so these are clean sources.
COPY rust/tripeaks ./rust/tripeaks

# Cross-compile for aarch64-unknown-linux-gnu and verify the result:
#   * it is really an ARM aarch64 ELF;
#   * its max GLIBC_ symbol version is <= 2.41 (the Pi's Debian trixie
#     glibc). Ubuntu 24.04's cross sysroot is 2.39, so this is a guard
#     against a future base-image bump, not a fix for a known failure.
RUN set -eux; \
    profile_flag=""; \
    case "${CARGO_PROFILE}" in \
        debug) ;; \
        release) profile_flag="--release" ;; \
        *) echo "error: CARGO_PROFILE must be 'debug' or 'release', got '${CARGO_PROFILE}'" >&2; exit 1 ;; \
    esac; \
    cd rust/tripeaks/tripeaks_godot; \
    cargo build --locked -p tripeaks_godot ${profile_flag}; \
    built="target/${CARGO_PROFILE}/libtripeaks_godot.so"; \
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

# Running the image copies the built library to the mounted /out directory
# (create it on the host first, e.g. `mkdir out`), e.g.:
#   docker run --rm -v "$PWD/out:/out" tripeaks-godot/extension:builder
ENV OUTPUT_SO=/workspace/rust/tripeaks/tripeaks_godot/target/${CARGO_PROFILE}/libtripeaks_godot.so
VOLUME ["/out"]
ENTRYPOINT ["/bin/sh", "-c", "mkdir -p /out && cp \"$OUTPUT_SO\" /out/libtripeaks_godot.so && file /out/libtripeaks_godot.so && ls -lh /out/libtripeaks_godot.so"]