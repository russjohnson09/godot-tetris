#!/bin/sh
# Build `gba_pong.gba`: compile the Rust game to a GBA ELF, then box it
# into a cartridge ROM with `agb-gbafix` (adds the Nintendo logo/header).
#
# Prerequisites:
#   * nightly Rust with the `rust-src` component (`rust-toolchain.toml`
#     pins this; run `rustup install` behaviour via a plain `cargo build`
#     in this directory on a normal dev machine)
#   * `agb-gbafix`:  cargo install agb-gbafix
#   * an emulator to run the result (mGBA):  ./gba_pong.gba
#
# Note: `.cargo/config.toml` (build target, linker script, `build-std`)
# is only picked up when cargo runs *inside* this directory, so this
# script `cd`s here first. If your environment pins a toolchain with
# `RUSTUP_TOOLCHAIN`, override it the way the script does below.
set -eu
cd "$(dirname "$0")"

if ! command -v agb-gbafix >/dev/null 2>&1; then
    echo "error: agb-gbafix not found in PATH" >&2
    echo "install it with: cargo install agb-gbafix" >&2
    exit 1
fi

# Prefer the directory-pinned nightly toolchain (see rust-toolchain.toml),
# which an ambient RUSTUP_TOOLCHAIN would otherwise shadow.
export RUSTUP_TOOLCHAIN=nightly

cargo build --release

agb-gbafix target/thumbv4t-none-eabi/release/gba_pong \
    -o gba_pong.gba \
    -t "GBA PONG" \
    -c GPNG \
    -p

ls -l gba_pong.gba
echo "Run it with: mgba gba_pong.gba   (or: mgba-qt gba_pong.gba)"
