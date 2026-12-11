#!/usr/bin/env bash
# Record a Godot game being played, headlessly, inside Docker.
#
# How it works:
#   1. Start a virtual X11 display with Xvfb sized to the game window.
#   2. Start ffmpeg capturing that display with x11grab (H.264 MP4).
#   3. Launch the Godot project on the virtual display (real rendering,
#      software OpenGL via Mesa/llvmpipe -- no GPU or host display needed).
#   4. "Play" the game by sending keystrokes with xdotool: focus the game
#      window, then press each key in INPUT_KEYS (default "1 2 Return",
#      which toggles both Othello players to AI and starts the game in
#      godot_othello, giving an AI-vs-AI match that plays itself).
#   5. After RECORD_SECONDS of gameplay, stop the game and ffmpeg so the
#      MP4 is properly finalised.
#
# Configuration (environment variables, all optional):
#   GODOT_PROJECT_DIR   Project to run            (default /workspace/godot_othello)
#   RECORD_OUTPUT       Output MP4 path           (default /out/godot_othello_gameplay.mp4)
#   RECORD_SECONDS      Seconds of gameplay after the keys are sent
#                                                   (default 20)
#   STARTUP_WAIT        Seconds to let Godot open before sending keys
#                       (default 6; slow/loaded machines may need more --
#                       focus is re-verified before every key anyway)
#   KEY_DELAY           Seconds between keystrokes (default 0.7)
#   INPUT_KEYS          Space-separated xdotool key names to send, in order
#                       e.g. INPUT_KEYS="Return"  (default "1 2 Return")
#   GODOT_WINDOW_TITLE  Substring of the game window title used to find and
#                       focus it                  (default "Godot Othello")
#   WIDTH / HEIGHT      Xvfb screen = video size; match the project's
#                       window size                (default 1152x648, the
#                       godot_othello viewport)
#   FPS                 Capture framerate          (default 30)
#
# Audio is intentionally not recorded: CI containers have no sound device.
# The game's own sounds fail gracefully (the soundboard crate) and the MP4
# is video-only.

set -euo pipefail

PROJECT_DIR="${GODOT_PROJECT_DIR:-/workspace/godot_othello}"
OUTPUT="${RECORD_OUTPUT:-/out/godot_othello_gameplay.mp4}"
RECORD_SECONDS="${RECORD_SECONDS:-20}"
STARTUP_WAIT="${STARTUP_WAIT:-6}"
KEY_DELAY="${KEY_DELAY:-0.7}"
INPUT_KEYS="${INPUT_KEYS:-1 2 Return}"
WINDOW_TITLE="${GODOT_WINDOW_TITLE:-Godot Othello}"
WIDTH="${WIDTH:-1152}"
HEIGHT="${HEIGHT:-648}"
FPS="${FPS:-30}"
DISPLAY_NUM="${DISPLAY_NUM:-99}"

export DISPLAY=":${DISPLAY_NUM}"
# No GPU exists under Xvfb; use Mesa's software rasteriser explicitly.
export LIBGL_ALWAYS_SOFTWARE=1

XVFB_PID=""
FFMPEG_PID=""
GODOT_PID=""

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

echo "==> Recording ${OUTPUT} with ffmpeg (x11grab, ${FPS} fps)"
ffmpeg -hide_banner -loglevel warning -y \
    -f x11grab -video_size "${WIDTH}x${HEIGHT}" -framerate "${FPS}" \
    -i "${DISPLAY}" \
    -c:v libx264 -preset veryfast -pix_fmt yuv420p \
    -movflags +faststart \
    "${OUTPUT}" &
FFMPEG_PID=$!

echo "==> Launching Godot project ${PROJECT_DIR}"
# --audio-driver Dummy: the recording is video-only, and Godot's ALSA
# driver conflicts with the extension's own rodio sink in containers
# (the headless editor import aborts the same way -- see Dockerfile).
godot --audio-driver Dummy --path "${PROJECT_DIR}" &
GODOT_PID=$!

echo "==> Waiting ${STARTUP_WAIT}s for the game window"
sleep "${STARTUP_WAIT}"

# Find the game window and give it keyboard focus. Xvfb has no window
# manager, so use xdotool's windowfocus (XSetInputFocus) directly, and
# park the pointer over the window (focus-follows-pointer cases).
WINDOW_ID=""
for _ in $(seq 1 40); do
    WINDOW_ID="$(xdotool search --name "${WINDOW_TITLE}" 2>/dev/null | head -n 1 || true)"
    if [ -n "${WINDOW_ID}" ]; then
        break
    fi
    sleep 0.5
done
if [ -z "${WINDOW_ID}" ]; then
    echo "ERROR: could not find a window matching '${WINDOW_TITLE}'" >&2
    xdotool search --name ".*" getwindowname %@ 2>/dev/null >&2 || true
    exit 1
fi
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

echo "==> Gameplay running; recording for another ${RECORD_SECONDS}s"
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
