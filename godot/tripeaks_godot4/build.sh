#!/bin/sh
set -eu
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
cargo build --manifest-path ../../rust/tripeaks/tripeaks_godot/Cargo.toml
