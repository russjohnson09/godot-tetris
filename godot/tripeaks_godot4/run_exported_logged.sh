#!/bin/sh
set -eu
cd "$(dirname "$0")"
# Logged launcher for the EXPORTED TriPeaks game: --print-fps + the
# pi/perf_monitor.py harness, writing to $TRIPEAKS_LOG_DIR with the same
# CSV/summary format as run_godot_logged.sh (editor workflow). Unlike the
# editor, no --path is passed: export templates are compiled with
# disable_path_overrides and abort if given one. The exported game loads
# its project from the embedded PCK and its GDExtension from
# libtripeaks_godot.so sitting next to the executable.

GAME="${TRIPEAKS_GAME:-$PWD/tripeaks-godot4}"
if [ ! -x "$GAME" ]; then
	echo "Exported game not found: $GAME" >&2
	exit 1
fi
LOG_DIR="${TRIPEAKS_LOG_DIR:-/tmp/tripeaks-godot4-performance}"
INTERVAL="${TRIPEAKS_SAMPLE_INTERVAL:-1.0}"
mkdir -p "$LOG_DIR"
if [ -z "${TRIPEAKS_AUDIO_DEVICE:-}" ]; then
	TRIPEAKS_AUDIO_DEVICE="plughw:CARD=vc4hdmi,DEV=0"
	export TRIPEAKS_AUDIO_DEVICE
fi
if [ -z "${LIBGL_ALWAYS_SOFTWARE+x}" ]; then
	LIBGL_ALWAYS_SOFTWARE=1
	export LIBGL_ALWAYS_SOFTWARE
fi
timestamp=$(date +%Y%m%d-%H%M%S)
engine_log="$LOG_DIR/engine-$timestamp.log"
perf_log="$LOG_DIR/performance-$timestamp.csv"
: > "$engine_log"
ln -sfn "$engine_log" "$LOG_DIR/engine-latest.log"
ln -sfn "$perf_log" "$LOG_DIR/performance-latest.csv"

echo "Godot engine log: $engine_log" >&2
echo "Performance log: $perf_log" >&2

# Fullscreen by default: the project's 480x320 window is tiny on a monitor;
# with window/stretch/mode=canvas_items the engine scales the canvas to the
# display. Disable with TRIPEAKS_FULLSCREEN=0 (e.g. for windowed runs).
if [ "${TRIPEAKS_FULLSCREEN:-1}" = "1" ]; then
	fullscreen_flag="--fullscreen"
else
	fullscreen_flag=""
fi

"$GAME" --rendering-driver "${TRIPEAKS_RENDERING_DRIVER:-opengl3_es}" \
	--audio-driver "${TRIPEAKS_AUDIO_DRIVER:-ALSA}" \
	${fullscreen_flag} \
	--print-fps "$@" >"$engine_log" 2>&1 &
godot_pid=$!
python3 "$(pwd)/pi/perf_monitor.py" "$godot_pid" "$perf_log" "$engine_log" "$INTERVAL" &
monitor_pid=$!

set +e
wait "$godot_pid"
rc=$?
set -e
wait "$monitor_pid" 2>/dev/null || true

if [ -s "$perf_log" ]; then
	summary=$(awk -F, 'NR > 1 { count++; sum_cpu += $4 + 0; if (($4 + 0) > max_cpu) max_cpu = $4 + 0; if (($5 + 0) > max_rss) max_rss = $5 + 0; if ($7 != "") last_fps = $7; if (($8 + 0) > max_temp) max_temp = $8 + 0; if (($9 + 0) > 0 && (min_arm_mhz == 0 || ($9 + 0) < min_arm_mhz)) min_arm_mhz = $9 + 0; if (($12 + 0) || ($13 + 0) || ($14 + 0) || ($15 + 0)) throttle_samples++; if ($11 != "") last_throttled = $11 } END { if (count) printf("Performance summary: samples=%d avg_cpu=%.1f%% max_cpu=%.1f%% max_godot_rss=%.1fMiB last_fps=%s max_temp=%.1fC min_arm_mhz=%d throttle_samples=%d/%d last_throttled=%s", count, sum_cpu / count, max_cpu, max_rss, last_fps, max_temp, min_arm_mhz, throttle_samples, count, last_throttled) }' "$perf_log")
	if [ -n "$summary" ]; then
		summary_log="$LOG_DIR/summary-$timestamp.txt"
		printf '%s\n' "$summary" > "$summary_log"
		ln -sfn "$summary_log" "$LOG_DIR/summary-latest.txt"
		ln -sfn "$summary_log" "$HOME/latest-godot4.txt"
		printf '\n\n%s\n' "$summary" >&2
		printf 'Performance summary file: %s\n\n' "$summary_log" >&2
	fi
fi
exit "$rc"