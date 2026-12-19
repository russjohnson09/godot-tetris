#!/usr/bin/env bash
# Record a Godot project being played, headlessly, inside Docker.
#
# How it works:
#   1. Start a virtual X11 display with Xvfb sized to the game window.
#   2. Optionally import the project (godot --import) so it is runnable.
#   3. Optionally start PulseAudio with a null sink so the game's audio
#      can be captured (AUDIO=1, the default when pulseaudio is
#      installed); ffmpeg records the sink's monitor source alongside
#      the x11grab video.
#   4. Start ffmpeg capturing the display (H.264 MP4, + AAC audio when
#      AUDIO=1).
#   5. Launch the Godot project on the virtual display (real rendering,
#      software OpenGL via Mesa/llvmpipe -- no GPU or host display needed).
#   6. "Play" the game by sending keystrokes with xdotool: focus the game
#      window (found by PID, or by GODOT_WINDOW_TITLE), then press each
#      key in INPUT_KEYS. Leave INPUT_KEYS empty for games that play
#      themselves (e.g. godot/marbles).
#   7. After RECORD_SECONDS, stop the game and ffmpeg so the MP4 is
#      properly finalised.
#
# Configuration (environment variables, all optional except
# GODOT_PROJECT_DIR):
#   GODOT_PROJECT_DIR   Project to run            (required, e.g.
#                                                   /workspace/godot/bpm)
#   RECORD_OUTPUT       Output MP4 path           (default /out/gameplay.mp4)
#   RECORD_SECONDS      Seconds recorded after startup/keys
#                                                   (default 20)
#   STARTUP_WAIT        Seconds to let Godot open before sending keys
#                       (default 6; slow/loaded machines may need more --
#                       focus is re-verified before every key anyway)
#   KEY_DELAY           Seconds between keystrokes (default 0.7)
#   INPUT_KEYS          Space-separated xdotool key names to send, in order.
#                       Empty (default) sends nothing -- for games that
#                       play themselves. e.g. INPUT_KEYS="1 2 Return"
#                       toggles both Othello players to AI and starts the
#                       game in godot_othello.
#   GODOT_WINDOW_TITLE  Optional substring of the game window title, used
#                       only as a fallback to find the window when the
#                       PID lookup fails. The window is normally found by
#                       the Godot process ID, so this is rarely needed.
#   WIDTH / HEIGHT      Xvfb screen = video size; match the project's
#                       window size                (default 1152x648)
#   FPS                 Capture framerate          (default 30)
#   GODOT_MAX_FPS       Cap the game's rendered fps (default: same as
#                       FPS). llvmpipe renders far faster than the capture
#                       rate; uncapped, x11grab samples unevenly-spaced
#                       game frames and the video judders. Matching the
#                       two gives one captured frame per rendered frame.
#   AUDIO               Record game audio via a PulseAudio null sink
#                       (default 1; silently disabled when pulseaudio is
#                       not installed, e.g. the othello example image)
#   IMPORT              Run `godot --import` before recording so an
#                       unimported mounted project becomes runnable
#                       (default 1; set 0 when the image already imported)
#   IMPORT_TIMEOUT      Seconds allowed for the import step (default 600)
#
# Audio: when AUDIO=1 and pulseaudio is available, the script starts a
# PulseAudio daemon with a null sink (no sound card needed), points the
# default sink at it, and captures the sink's monitor with ffmpeg's
# pulse input. Godot is launched with its default PulseAudio driver so
# its sounds land in the sink; any ALSA client is routed there too when
# /etc/asound.conf maps the default PCM to pulse (see Dockerfile.record).
# Set AUDIO=0 to force video-only (Godot then runs with
# --audio-driver Dummy).

set -euo pipefail

PROJECT_DIR="${GODOT_PROJECT_DIR:?GODOT_PROJECT_DIR must be set (e.g. /workspace/godot/bpm)}"
OUTPUT="${RECORD_OUTPUT:-/out/gameplay.mp4}"
RECORD_SECONDS="${RECORD_SECONDS:-20}"
STARTUP_WAIT="${STARTUP_WAIT:-6}"
KEY_DELAY="${KEY_DELAY:-0.7}"
INPUT_KEYS="${INPUT_KEYS:-}"
WINDOW_TITLE="${GODOT_WINDOW_TITLE:-}"
WIDTH="${WIDTH:-1152}"
HEIGHT="${HEIGHT:-648}"
FPS="${FPS:-30}"
GODOT_MAX_FPS="${GODOT_MAX_FPS:-${FPS}}"
AUDIO="${AUDIO:-1}"
IMPORT="${IMPORT:-1}"
IMPORT_TIMEOUT="${IMPORT_TIMEOUT:-600}"
DISPLAY_NUM="${DISPLAY_NUM:-99}"
PULSE_SINK="godot_rec"
PULSE_MONITOR="${PULSE_SINK}.monitor"

export DISPLAY=":${DISPLAY_NUM}"
# No GPU exists under Xvfb; use Mesa's software rasteriser explicitly.
export LIBGL_ALWAYS_SOFTWARE=1

XVFB_PID=""
FFMPEG_PID=""
GODOT_PID=""
AUDIO_ENABLED=0

cleanup() {
    # Stop anything still running so ffmpeg can finalise the MP4.
    if [ -n "${GODOT_PID}" ]; then
        kill -TERM "${GODOT_PID}" 2>/dev/null || true
        wait "${GODOT_PID}" 2>/dev/null || true
    fi
    if [ -n "${FFMPEG_PID}" ]; then
        kill -INT "${FFMPEG_PID}" 2>/dev/null || true
        wait "${FFMPEG_PID}" 2>/dev/null || true
    fi
    if [ -n "${XVFB_PID}" ]; then
        kill -TERM "${XVFB_PID}" 2>/dev/null || true
        wait "${XVFB_PID}" 2>/dev/null || true
    fi
}
trap cleanup EXIT

mkdir -p "$(dirname "${OUTPUT}")"

echo "==> Starting Xvfb on ${DISPLAY} (${WIDTH}x${HEIGHT})"
Xvfb "${DISPLAY}" -screen 0 "${WIDTH}x${HEIGHT}x24" &
XVFB_PID=$!
# Wait until the display accepts connections instead of guessing a sleep.
for _ in $(seq 1 50); do
    if xdpyinfo >/dev/null 2>&1; then
        break
    fi
    sleep 0.2
done

# Import the project so a freshly mounted/checked-out tree is runnable.
# Runs under Xvfb (not --headless): the headless editor can abort while
# loading editor layout and extension scenes -- see build-scripts/README.MD.
# --audio-driver Dummy keeps this step independent of PulseAudio.
if [ "${IMPORT}" = "1" ] && [ -f "${PROJECT_DIR}/project.godot" ]; then
    echo "==> Importing ${PROJECT_DIR} (timeout ${IMPORT_TIMEOUT}s)"
    timeout "${IMPORT_TIMEOUT}" godot --rendering-driver opengl3 \
        --audio-driver Dummy --import --path "${PROJECT_DIR}"
elif [ "${IMPORT}" = "1" ]; then
    echo "WARNING: ${PROJECT_DIR}/project.godot not found; skipping import" >&2
fi

# Set up audio capture: PulseAudio daemon + a null sink whose monitor
# ffmpeg records. No sound card is required -- the sink just mixes
# whatever the game plays into a virtual device.
if [ "${AUDIO}" = "1" ] && command -v pulseaudio >/dev/null 2>&1 \
        && command -v pactl >/dev/null 2>&1; then
    echo "==> Starting PulseAudio with null sink '${PULSE_SINK}'"
    pulseaudio --start --exit-idle-time=-1 >/dev/null 2>&1 || true
    for _ in $(seq 1 50); do
        if pactl info >/dev/null 2>&1; then
            break
        fi
        sleep 0.2
    done
    if pactl info >/dev/null 2>&1; then
        pactl load-module module-null-sink sink_name="${PULSE_SINK}" \
            sink_properties=device.description=GodotRecording >/dev/null 2>&1 || true
        pactl set-default-sink "${PULSE_SINK}" >/dev/null 2>&1 || true
        AUDIO_ENABLED=1
    else
        echo "WARNING: PulseAudio did not start; recording video-only" >&2
    fi
else
    echo "==> Audio disabled (AUDIO=${AUDIO} or pulseaudio not installed); recording video-only"
fi

if [ "${AUDIO_ENABLED}" = "1" ]; then
    echo "==> Recording ${OUTPUT} with ffmpeg (x11grab + pulse audio, ${FPS} fps)"
else
    echo "==> Recording ${OUTPUT} with ffmpeg (x11grab, video-only, ${FPS} fps)"
fi
FFMPEG_ARGS=(
    -hide_banner -loglevel warning -y
    -f x11grab -video_size "${WIDTH}x${HEIGHT}" -framerate "${FPS}" \
    -thread_queue_size 512 -i "${DISPLAY}"
)
if [ "${AUDIO_ENABLED}" = "1" ]; then
    FFMPEG_ARGS+=(-f pulse -i "${PULSE_MONITOR}")
    FFMPEG_ARGS+=(-map 0:v:0 -map 1:a:0 -c:a aac -b:a 128k)
else
    FFMPEG_ARGS+=(-map 0:v:0)
fi
FFMPEG_ARGS+=(
    -c:v libx264 -preset veryfast -pix_fmt yuv420p
    -movflags +faststart -shortest "${OUTPUT}"
)
ffmpeg "${FFMPEG_ARGS[@]}" &
FFMPEG_PID=$!

GODOT_ARGS=(--path "${PROJECT_DIR}" --max-fps "${GODOT_MAX_FPS}")
if [ "${AUDIO_ENABLED}" != "1" ]; then
    # No PulseAudio sink to play into: use the dummy driver so the game
    # does not fail trying to open a sound device.
    GODOT_ARGS+=(--audio-driver Dummy)
fi

echo "==> Launching Godot project ${PROJECT_DIR}"
godot "${GODOT_ARGS[@]}" &
GODOT_PID=$!

echo "==> Waiting ${STARTUP_WAIT}s for the game window"
sleep "${STARTUP_WAIT}"

# Find the game window. Prefer the Godot process ID (robust against
# window-title differences like "(DEBUG)" suffixes); fall back to a
# title substring match when GODOT_WINDOW_TITLE is set.
WINDOW_ID=""
for _ in $(seq 1 40); do
    WINDOW_ID="$(xdotool search --pid "${GODOT_PID}" 2>/dev/null | head -n 1 || true)"
    if [ -z "${WINDOW_ID}" ] && [ -n "${WINDOW_TITLE}" ]; then
        WINDOW_ID="$(xdotool search --name "${WINDOW_TITLE}" 2>/dev/null | head -n 1 || true)"
    fi
    if [ -n "${WINDOW_ID}" ]; then
        break
    fi
    sleep 0.5
done
if [ -z "${WINDOW_ID}" ]; then
    echo "ERROR: could not find the game window (pid ${GODOT_PID}${WINDOW_TITLE:+, title '${WINDOW_TITLE}'})" >&2
    xdotool search --name ".*" getwindowname %@ 2>/dev/null >&2 || true
    exit 1
fi
echo "==> Game window ${WINDOW_ID} found"

if [ -n "${INPUT_KEYS}" ]; then
    echo "==> Sending keys to window ${WINDOW_ID}: ${INPUT_KEYS}"

    # Send one keystroke with the game window verified to hold keyboard
    # focus. A fixed startup sleep is not enough on its own: Godot can
    # (re)map/grab focus a few seconds after launch under llvmpipe, and
    # keystrokes sent to the root window are silently lost. Xvfb has no
    # window manager, so focus is set directly with windowfocus
    # (XSetInputFocus) and checked with getwindowfocus before every key.
    send_key() {
        local key="$1"
        local tries=0
        local focused=""
        while [ "${tries}" -lt 20 ]; do
            xdotool windowfocus --sync "${WINDOW_ID}" >/dev/null 2>&1 || true
            focused="$(xdotool getwindowfocus 2>/dev/null || true)"
            if [ "${focused}" = "${WINDOW_ID}" ]; then
                break
            fi
            sleep 0.25
            tries=$((tries + 1))
        done
        if [ "${focused}" != "${WINDOW_ID}" ]; then
            echo "WARNING: could not verify keyboard focus on window ${WINDOW_ID}; sending '${key}' anyway" >&2
        fi
        xdotool mousemove --window "${WINDOW_ID}" $((WIDTH / 2)) $((HEIGHT / 2)) >/dev/null 2>&1 || true
        xdotool key "${key}"
        sleep "${KEY_DELAY}"
    }

    for key in ${INPUT_KEYS}; do
        send_key "${key}"
    done
else
    echo "==> No INPUT_KEYS set; letting the game play itself"
fi

echo "==> Recording for another ${RECORD_SECONDS}s"
sleep "${RECORD_SECONDS}"

echo "==> Stopping the game and finalising the video"
kill -TERM "${GODOT_PID}" 2>/dev/null || true
wait "${GODOT_PID}" 2>/dev/null || true
GODOT_PID=""

sleep 1
kill -INT "${FFMPEG_PID}" 2>/dev/null || true
wait "${FFMPEG_PID}" 2>/dev/null || true
FFMPEG_PID=""

if [ ! -s "${OUTPUT}" ]; then
    echo "ERROR: ${OUTPUT} was not created or is empty" >&2
    exit 1
fi

echo "==> Done: ${OUTPUT}"
if command -v ffprobe >/dev/null 2>&1; then
    ffprobe -hide_banner -loglevel error \
        -show_entries format=duration,size \
        -show_entries stream=codec_name,width,height,r_frame_rate \
        "${OUTPUT}"
fi
