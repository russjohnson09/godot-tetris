#!/bin/sh
set -eu
cd "$(dirname "$0")/rust"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
export GODOT_BIN="${GODOT_BIN:-$(cd .. && pwd)/godot3-xvfb.sh}"
LLVM19="$HOME/.local/opt/libclang19/root/usr/lib/llvm-19"
if [ -z "${LIBCLANG_PATH:-}" ] && [ -d "$LLVM19/lib" ]; then
	export LIBCLANG_PATH="$LLVM19/lib"
fi
if [ -z "${BINDGEN_EXTRA_CLANG_ARGS:-}" ] && [ -d "$LLVM19/lib/clang/19" ]; then
	export BINDGEN_EXTRA_CLANG_ARGS="-resource-dir=$LLVM19/lib/clang/19"
fi
cargo build
cd ..
mkdir -p bin
cp rust/target/debug/libtripeaks_godot3.so bin/libtripeaks_godot3.so
