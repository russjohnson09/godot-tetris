#!/bin/sh
set -eu
cd "$(dirname "$0")/rust"
export GODOT_BIN="${GODOT_BIN:-${GODOT3:-godot3}}"
cargo build
cd ..
mkdir -p bin
cp rust/target/debug/libcheckers_godot3.so bin/libcheckers_godot3.so
