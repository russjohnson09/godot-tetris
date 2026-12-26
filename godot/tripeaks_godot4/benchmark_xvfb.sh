#!/bin/sh
set -eu
cd "$(dirname "$0")"
./build.sh
./import.sh
if [ -e override.cfg ]; then
	echo "benchmark_xvfb.sh cannot run while override.cfg exists" >&2
	exit 1
fi
cleanup() {
	rm -f override.cfg
}
trap cleanup EXIT
cat > override.cfg <<'OVERRIDE'
[application]
run/low_processor_mode=false
OVERRIDE
GODOT4="${GODOT4:-godot}"
if [ ! -x "$GODOT4" ] && [ -x "$HOME/.local/bin/godot" ]; then
	GODOT4="$HOME/.local/bin/godot"
fi
if [ -z "${LIBGL_ALWAYS_SOFTWARE+x}" ]; then
	LIBGL_ALWAYS_SOFTWARE=1
	export LIBGL_ALWAYS_SOFTWARE
fi
echo "Measuring continuous rendering with low_processor_mode temporarily disabled."
set +e
timeout "${BENCHMARK_SECONDS:-20}" xvfb-run -a -s "-screen 0 480x320x24" "$GODOT4" --path . --rendering-driver "${TRIPEAKS_RENDERING_DRIVER:-opengl3_es}" --audio-driver Dummy --print-fps --resolution 480x320
rc=$?
set -e
if [ "$rc" -eq 124 ]; then
	exit 0
fi
exit "$rc"
