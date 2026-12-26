#!/bin/sh
set -eu
cd "$(dirname "$0")"
if [ ! -f bin/libtripeaks_godot3.so ]; then
	./build.sh
fi
./import.sh
if [ -e override.cfg ]; then
	echo "benchmark_xvfb.sh cannot run while override.cfg exists" >&2
	exit 1
fi
cleanup() {
	rm -f override.cfg
}
trap cleanup EXIT
cat > override.cfg <<'EOF'
[application]
run/low_processor_mode=false
EOF
GODOT3="${GODOT3:-$HOME/.local/opt/godot3/Godot_v3.6-stable_linux.arm64}"
echo "Measuring continuous rendering with low_processor_mode temporarily disabled."
set +e
timeout "${BENCHMARK_SECONDS:-20}" xvfb-run -a -s "-screen 0 480x320x24" "$GODOT3" --path . --video-driver GLES2 --audio-driver Dummy --print-fps --resolution 480x320
rc=$?
set -e
if [ "$rc" -eq 124 ]; then
	exit 0
fi
exit "$rc"
