#!/usr/bin/env bash
# Capture a screenshot PNG for every ggez game in this repo.
#
# How it works:
#   1. Each ggez app supports the GGEZ_SCREENSHOT environment
#      variable: when set to an output PNG path, the app starts a
#      game, renders one frame to an off-screen image, saves it to
#      that path, and quits (see `capture_screenshot` in each app).
#   2. This script builds each app and runs it once with that
#      variable set, writing rust/<game>/screenshots/<game>.png.
#   3. Headless runs use Xvfb when DISPLAY is unset, and a null
#      ALSA device (no sound card exists in CI/headless shells).
#
# Configuration (environment variables, all optional):
#   SCREENSHOT_TIMEOUT  Seconds to allow each capture run
#                       (default 60)
#
# Games covered (every ggez app that supports GGEZ_SCREENSHOT; the
# ggez chat client in rust/openrouter_chat is not a game and is
# skipped):
#   tetris, klondike, mancala, checkers, pyramid, golf, tripeaks,
#   othello, scrabble, chess, chinese_checkers, canasta, marbles,
#   math_quiz, peggle, spider_solitaire, tower_of_hanoi, wine_glasses,
#   golf_kids (GUI)
#
# A game whose capture fails is reported and skipped rather than
# aborting the run, so one broken app does not cost the rest their
# snapshots; the script still exits non-zero at the end if anything
# failed.
#
# Tetris runs at scale 3.2 (1600px wide): its ggez 0.9
# `Image::to_pixels` does not pad rows to the GPU-required
# 256-byte alignment, so read-back panics unless the width in
# pixels is a multiple of 64 -- 500px (scale 1.0) is not, 1600px is.
# (ggez 0.10, used by the other games, pads correctly.)

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TIMEOUT="${SCREENSHOT_TIMEOUT:-60}"

# No sound card in headless environments: point ALSA at its null
# device for these runs only (the captures are silent anyway).
ALSA_DIR="$(mktemp -d)"
trap 'rm -rf "${ALSA_DIR}"' EXIT
printf 'pcm.!default { type null }\nctl.!default { type null }\n' > "${ALSA_DIR}/asoundrc"
export ALSA_CONFIG_PATH="${ALSA_DIR}/asoundrc"

WRAPPER=()
if [ -z "${DISPLAY:-}" ]; then
    if command -v xvfb-run >/dev/null 2>&1; then
        # 1728x2200 fits the largest window (tetris at scale 3.2).
        WRAPPER=(xvfb-run -a -s "-screen 0 1728x2200x24")
    else
        echo "ERROR: DISPLAY is unset and xvfb-run was not found" >&2
        exit 1
    fi
fi

FAILED=()

# capture_one <crate-dir> <binary> <output-png relative to repo root> [extra app args...]
capture_one() {
    local dir="$1" bin="$2" out="$3"
    shift 3
    mkdir -p "$(dirname "${ROOT}/${out}")"
    rm -f "${ROOT}/${out}"
    echo "==> ${bin} -> ${out}"
    if ! (
        cd "${ROOT}/${dir}"
        cargo build --bin "${bin}"
        GGEZ_SCREENSHOT="${ROOT}/${out}" timeout "${TIMEOUT}" \
            "${WRAPPER[@]}" "./target/debug/${bin}" "$@"
    ); then
        echo "WARN: capture failed for ${bin} (${out})" >&2
        FAILED+=("${bin}")
        return 0
    fi
    if [ ! -s "${ROOT}/${out}" ]; then
        echo "WARN: ${out} was not created or is empty" >&2
        FAILED+=("${bin}")
    fi
}

capture_one rust/tetris     tetris       rust/tetris/screenshots/tetris.png 3.2
# The ggez 0.10 games are members of the shared rust/ workspace
# (rust/Cargo.toml), so they build from rust/ and their binaries land
# in the shared rust/target/debug/ directory.
capture_one rust          klondike     rust/klondike/screenshots/klondike.png
capture_one rust          mancala      rust/mancala/screenshots/mancala.png
capture_one rust          checkers     rust/checkers/screenshots/checkers.png
capture_one rust          pyramid      rust/pyramid/screenshots/pyramid.png
capture_one rust          golf         rust/golf/screenshots/golf.png
capture_one rust          tripeaks     rust/tripeaks/screenshots/tripeaks.png
capture_one rust          scrabble     rust/scrabble/screenshots/scrabble.png
capture_one rust          chess        rust/chess/screenshots/chess.png
capture_one rust          chinese_checkers rust/chinese_checkers/screenshots/chinese_checkers.png
capture_one rust          canasta       rust/canasta/screenshots/canasta.png
capture_one rust          marbles      rust/marbles/screenshots/marbles.png
capture_one rust          math_quiz    rust/math_quiz/screenshots/math_quiz.png
capture_one rust          peggle       rust/peggle/screenshots/peggle.png
capture_one rust          spider_solitaire rust/spider_solitaire/screenshots/spider_solitaire.png
capture_one rust          tower_of_hanoi rust/tower_of_hanoi/screenshots/tower_of_hanoi.png
capture_one rust          wine_glasses rust/wine_glasses/screenshots/wine_glasses.png
# golf_kids is a member of the shared rust/ workspace; the ggez app is the
# golf_kids_gui bin (the golf_kids bin is the terminal UI).
capture_one rust/golf_kids golf_kids_gui rust/golf_kids/screenshots/golf_kids.png

# Othello's sprites/sounds are Git LFS files (*.png/*.wav): a clone
# made without LFS contains text pointer files instead, which fail
# to decode at startup. Pull the real files when needed/available.
if head -c 32 "${ROOT}/rust/othello/assets/board.png" | grep -q "git-lfs"; then
    git -C "${ROOT}" lfs pull --include="rust/othello/assets/*" --exclude="" || true
fi
if head -c 32 "${ROOT}/rust/othello/assets/board.png" | grep -q "git-lfs"; then
    echo "ERROR: rust/othello/assets/board.png is a Git LFS pointer." >&2
    echo "Run 'git lfs pull' (or delete rust/othello/assets/* and run the" >&2
    echo "generate_assets/generate_sounds bins), then re-run this script." >&2
    exit 1
fi
capture_one rust/othello    othello_game rust/othello/screenshots/othello.png

if [ "${#FAILED[@]}" -gt 0 ]; then
    echo "==> Done with failures: ${FAILED[*]}" >&2
    exit 1
fi
echo "==> Done: all ggez game screenshots captured"
