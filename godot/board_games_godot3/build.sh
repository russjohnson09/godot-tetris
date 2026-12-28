#!/bin/sh
# Build the board-games GDNative library and copy it into bin/ (the
# board_games_godot3.gdnlib points at res://bin/). The single crate
# lives in godot/board_games_godot3/rust and registers every class
# (KlondikeCore, SpiderCore, GolfCore, TriPeaksCore, ChessCore,
# CheckersCore, FirebaseAuth) from one init.
#
# Pass --no-default-features via NO_DEFAULT_FEATURES=1 to build against
# the vendored gdnative_api.json (no Godot 3 binary needed at build
# time); the default features regenerate the API JSON from a GODOT3
# binary.
#
# Checkers online play is stubbed unconditionally (checkers_network_wasm
# backs every checkers_network:: call with "unavailable" errors), so no
# extra feature flags are needed.
set -eu
cd "$(dirname "$0")"

features=""
if [ "${NO_DEFAULT_FEATURES:-0}" = "1" ]; then
	features="--no-default-features"
fi

mkdir -p bin
(
	cd rust
	cargo build $features
)
if [ -f rust/target/debug/board_games_godot3.dll ]; then
	cp rust/target/debug/board_games_godot3.dll bin/board_games_godot3.dll
elif [ -f rust/target/debug/libboard_games_godot3.so ]; then
	cp rust/target/debug/libboard_games_godot3.so bin/libboard_games_godot3.so
else
	echo "error: no library produced for board_games_godot3" >&2
	exit 1
fi
echo "GDNative library copied into bin/."
