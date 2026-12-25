#!/usr/bin/env bash
# Record a short MP4 of every ggez game in this repo, headlessly.
#
# How it works:
#   1. Starts one Xvfb virtual display (no GPU, host display, or
#      window manager needed; Mesa's lavapipe software Vulkan driver
#      -- the mesa-vulkan-drivers package -- provides the adapter wgpu
#      renders through; its GL backend cannot present under Xvfb).
#   2. For each game: builds the binary, launches it on the display,
#      finds its window with `xdotool search --pid`, reads the window
#      geometry with `xdotool getwindowgeometry`, then records just
#      that window with ffmpeg's x11grab `-window_id` for
#      RECORD_SECONDS and kills the game.
#   3. Games idle on their title/menu screen -- no input is sent.
#      Audio is not recorded (the games' cpal/ALSA output goes to a
#      null device, same as capture-ggez-screenshots.sh).
#
# A game that fails to build, never opens a window, or produces an
# empty file is reported and skipped rather than aborting the run;
# the script still exits non-zero at the end if anything failed.
#
# Configuration (environment variables, all optional):
#   RECORD_SECONDS  Seconds recorded per game    (default 15)
#   RECORD_DIR      Output directory             (default <repo>/recordings/rust)
#   FPS             Capture framerate            (default 30)
#   XVFB_SCREEN     Xvfb screen geometry         (default 1920x1200x24)
#   WINDOW_WAIT     Seconds to wait for the game window (default 45;
#                   the rust/ workspace builds all deps on first run,
#                   but the *window* wait starts after the build)
#
# Requires: xvfb, xdotool, ffmpeg, cargo. Same game list as
# capture-ggez-screenshots.sh (every app supporting GGEZ_SCREENSHOT,
# plus golf_kids_gui; the openrouter_chat ggez chat client is skipped).

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RECORD_SECONDS="${RECORD_SECONDS:-15}"
RECORD_DIR="${RECORD_DIR:-${ROOT}/recordings/rust}"
FPS="${FPS:-30}"
XVFB_SCREEN="${XVFB_SCREEN:-1920x1200x24}"
WINDOW_WAIT="${WINDOW_WAIT:-45}"

# No sound card in headless environments: point ALSA at its null
# device for these runs only (the recordings are silent anyway).
ALSA_DIR="$(mktemp -d)"
trap 'rm -rf "${ALSA_DIR}"' EXIT
printf 'pcm.!default { type null }\nctl.!default { type null }\n' > "${ALSA_DIR}/asoundrc"
export ALSA_CONFIG_PATH="${ALSA_DIR}/asoundrc"

if [ -z "${DISPLAY:-}" ]; then
    if ! command -v Xvfb >/dev/null 2>&1; then
        echo "ERROR: DISPLAY is unset and Xvfb was not found" >&2
        exit 1
    fi
    export DISPLAY=":${DISPLAY_NUM:-98}"
    Xvfb "${DISPLAY}" -screen 0 "${XVFB_SCREEN}" &
    XVFB_PID=$!
    for _ in $(seq 1 50); do
        if xdpyinfo >/dev/null 2>&1; then
            break
        fi
        sleep 0.2
    done
fi

mkdir -p "${RECORD_DIR}"
FAILED=()
GAME_PID=""
FFMPEG_PID=""

cleanup() {
    [ -n "${GAME_PID}" ] && kill -TERM "${GAME_PID}" 2>/dev/null || true
    [ -n "${FFMPEG_PID}" ] && kill -INT "${FFMPEG_PID}" 2>/dev/null || true
    [ -n "${XVFB_PID:-}" ] && kill -TERM "${XVFB_PID}" 2>/dev/null || true
}
trap 'cleanup; rm -rf "${ALSA_DIR}"' EXIT

# record_one <crate-dir> <binary> <output-basename> [extra app args...]
# The binary is built in <crate-dir> (a workspace root for shared
# workspaces, the crate dir for standalone ones) and run with that
# directory as cwd -- the same layout capture-ggez-screenshots.sh uses.
record_one() {
    local dir="$1" bin="$2" name="$3"
    shift 3
    local out="${RECORD_DIR}/${name}.mp4"
    rm -f "${out}"
    echo "==> ${bin} -> ${out}"

    if ! (
        cd "${ROOT}/${dir}"
        cargo build --bin "${bin}"
    ); then
        echo "WARN: build failed for ${bin}" >&2
        FAILED+=("${bin}")
        return 0
    fi

    (
        cd "${ROOT}/${dir}"
        exec ./target/debug/"${bin}" "$@"
    ) &
    GAME_PID=$!

    # Wait for the game window (SDL2 maps it a moment after launch).
    local wid="" tries=0
    while [ "${tries}" -lt "${WINDOW_WAIT}" ]; do
        wid="$(xdotool search --pid "${GAME_PID}" 2>/dev/null | head -n 1 || true)"
        [ -n "${wid}" ] && break
        if ! kill -0 "${GAME_PID}" 2>/dev/null; then
            break
        fi
        sleep 1
        tries=$((tries + 1))
    done

    if [ -z "${wid}" ]; then
        echo "WARN: no window appeared for ${bin} (pid ${GAME_PID})" >&2
        kill -TERM "${GAME_PID}" 2>/dev/null || true
        wait "${GAME_PID}" 2>/dev/null || true
        GAME_PID=""
        FAILED+=("${bin}")
        return 0
    fi

    # Window geometry for -video_size (x11grab -window_id still wants it
    # on some ffmpeg builds).
    local geom
    geom="$(xdotool getwindowgeometry "${wid}" 2>/dev/null | awk '/Geometry:/{print $2}')"
    local w="${geom%x*}" h="${geom#*x}"
    if [ -z "${w}" ] || [ -z "${h}" ]; then
        w=800; h=600
    fi

    # The timeout guards against ffmpeg hanging if the window disappears
    # mid-recording; -t bounds the normal case.
    timeout $((RECORD_SECONDS + 30)) ffmpeg -hide_banner -loglevel warning -y \
        -f x11grab -framerate "${FPS}" -window_id "${wid}" \
        -video_size "${w}x${h}" -i "${DISPLAY}" \
        -t "${RECORD_SECONDS}" \
        -c:v libx264 -preset veryfast -pix_fmt yuv420p \
        "${out}" &
    FFMPEG_PID=$!

    # ffmpeg exits on its own after -t; give it a moment, then stop the game.
    wait "${FFMPEG_PID}" 2>/dev/null || true
    FFMPEG_PID=""
    kill -TERM "${GAME_PID}" 2>/dev/null || true
    wait "${GAME_PID}" 2>/dev/null || true
    GAME_PID=""

    if [ ! -s "${out}" ]; then
        echo "WARN: ${out} was not created or is empty" >&2
        FAILED+=("${bin}")
    fi
}

# Every ggez game is its own workspace rooted at rust/<game>/, so each
# builds from its game dir and its binary lands in rust/<game>/target/debug/.
record_one rust/tetris     tetris       tetris
record_one rust/klondike   klondike     klondike
record_one rust/mancala    mancala      mancala
record_one rust/checkers   checkers     checkers
record_one rust/pyramid    pyramid      pyramid
record_one rust/golf       golf         golf
record_one rust/tripeaks   tripeaks     tripeaks
record_one rust/scrabble   scrabble     scrabble
record_one rust/chess      chess        chess
record_one rust/chinese_checkers chinese_checkers chinese_checkers
record_one rust/canasta    canasta      canasta
record_one rust/marbles    marbles      marbles
record_one rust/math_quiz  math_quiz    math_quiz
record_one rust/peggle     peggle       peggle
record_one rust/spider_solitaire spider_solitaire spider_solitaire
record_one rust/tower_of_hanoi tower_of_hanoi tower_of_hanoi
record_one rust/wine_glasses wine_glasses wine_glasses
record_one rust/golf_kids golf_kids_gui golf_kids

# Othello's sprites/sounds are Git LFS files; same guard as
# capture-ggez-screenshots.sh.
if head -c 32 "${ROOT}/rust/othello/assets/board.png" | grep -q "git-lfs"; then
    git -C "${ROOT}" lfs pull --include="rust/othello/assets/*" --exclude="" || true
fi
if head -c 32 "${ROOT}/rust/othello/assets/board.png" | grep -q "git-lfs"; then
    echo "WARN: rust/othello/assets/board.png is a Git LFS pointer; skipping othello" >&2
    FAILED+=("othello_game")
else
    record_one rust/othello othello_game othello
fi

if [ "${#FAILED[@]}" -gt 0 ]; then
    echo "==> Done with failures: ${FAILED[*]}" >&2
    exit 1
fi
echo "==> Done: all ggez game videos recorded under ${RECORD_DIR}"
