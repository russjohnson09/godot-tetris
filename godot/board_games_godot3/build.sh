#!/bin/sh
# Build every board-game GDNative crate and copy the library into bin/
# (the *.gdnlib files point at res://bin/). Each crate lives in its own
# godot/<name>_godot3/rust workspace, so this loops over them rather
# than building one combined workspace.
#
# Like the per-crate build.sh scripts, pass --no-default-features to
# build against the vendored gdnative_api.json (no Godot 3 binary needed
# at build time); the default features regenerate the API JSON from a
# GODOT3 binary. Set NO_DEFAULT_FEATURES=1 for that.
#
# Checkers online play is stubbed unconditionally (checkers_network_wasm
# backs every checkers_network:: call with "unavailable" errors), so no
# extra feature flags are needed for any crate.
set -eu
cd "$(dirname "$0")"

crates="klondike spider golf tripeaks chess checkers firebase_auth"
features=""
if [ "${NO_DEFAULT_FEATURES:-0}" = "1" ]; then
	features="--no-default-features"
fi

mkdir -p bin
for name in $crates; do
	echo "=== $name ==="
	(
		cd "../${name}_godot3/rust"
		cargo build $features
	)
	if [ -f "../${name}_godot3/rust/target/debug/${name}_godot3.dll" ]; then
		cp "../${name}_godot3/rust/target/debug/${name}_godot3.dll" "bin/${name}_godot3.dll"
	elif [ -f "../${name}_godot3/rust/target/debug/lib${name}_godot3.so" ]; then
		cp "../${name}_godot3/rust/target/debug/lib${name}_godot3.so" "bin/lib${name}_godot3.so"
	else
		echo "error: no library produced for $name" >&2
		exit 1
	fi
done
echo "All GDNative libraries copied into bin/."