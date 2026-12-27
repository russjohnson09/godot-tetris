#!/bin/sh
set -eu
cd "$(dirname "$0")/rust"
# The `custom-godot` feature regenerates the GDNative API JSON by
# invoking a Godot 3 binary at build time; point GODOT_BIN (or GODOT3)
# at it. On the Pi that is the GLES2 Godot 3.x binary.
export GODOT_BIN="${GODOT_BIN:-${GODOT3:-godot3}}"
cargo build
cd ..
mkdir -p bin
cp rust/target/debug/libklondike_godot3.so bin/libklondike_godot3.so
