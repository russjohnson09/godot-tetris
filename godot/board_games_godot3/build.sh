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
# Set NO_NETWORK=1 to build checkers without the WebRTC/Firebase online
# play stack (webrtc/tokio/rustls/reqwest is the bulk of a Pi build);
# checkers then links the lightweight no-network stub and online-play
# actions return an error. The other crates are unaffected.
set -eu
cd "$(dirname "$0")"

crates="klondike spider golf tripeaks chess checkers firebase_auth"
features=""
if [ "${NO_DEFAULT_FEATURES:-0}" = "1" ]; then
	features="--no-default-features"
fi
# checkers-only feature flags: keep custom-godot when NO_DEFAULT_FEATURES
# is not set, but always drop the default `network` feature.
checkers_extra=""
if [ "${NO_NETWORK:-0}" = "1" ]; then
	if [ "${NO_DEFAULT_FEATURES:-0}" = "1" ]; then
		checkers_extra="--no-default-features"
	else
		checkers_extra="--no-default-features --features custom-godot"
	fi
fi

mkdir -p bin
for name in $crates; do
	echo "=== $name ==="
	extra=""
	if [ "$name" = "checkers" ]; then
		extra="$checkers_extra"
	fi
	(
		cd "../${name}_godot3/rust"
		cargo build $features $extra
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