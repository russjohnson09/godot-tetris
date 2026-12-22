#!/usr/bin/env bash
# Regenerate the mobile-size screenshots in
# godot/checkers/screenshots/mobile-<W>x<H>/ by running the
# capture harness scene (tools/capture_mobile_screenshots.tscn)
# in the real game at phone-sized windows. See the "Mobile
# screenshots" section of godot/checkers/README.md for what each
# PNG shows and what to look for when reviewing a regenerated
# set.
#
# The screenshots/ tree is git-ignored (see ../.gitignore): the
# PNGs are not committed. On demand in CI they are produced by
# capture-godot-checkers-mobile-screenshots.yml
# (copy it into .github/workflows/, then run it manually), which
# uploads them as the `godot-checkers-mobile-screenshots`
# workflow artifact and posts the artifact link to Slack.
#
# How it works:
#   1. Builds the CheckersCore extension (without it the game
#      scenes have no core to bind to and nothing is drawn).
#   2. Imports the project under Xvfb (not --headless: the bare
#      headless editor aborts in containers, see README/build-
#      scripts notes), so the extension registers.
#   3. For each size, runs the harness scene at that window
#      size; it instances main.tscn, drives it through menu ->
#      local game -> online popup (no network: the popup is
#      shown directly, see the harness header), and saves
#      viewport PNGs, then quits 0 (non-zero if any capture
#      failed).
#   4. Verifies every expected PNG exists, is non-empty, and is
#      exactly the requested pixel size.
#
# Configuration (environment variables, all optional):
#   SCREENSHOT_SIZE       One WxH size to capture at, replacing
#                         the default set below.
#   SCREENSHOT_DIR        Output directory, absolute or relative
#                         to the repository root; must be inside
#                         godot/checkers/ (the harness saves via
#                         res:// paths -- see its header). Only
#                         honoured with a single SCREENSHOT_SIZE
#                         (with the default set there are two
#                         directories, screenshots/mobile-<size>/
#                         each).
#   GODOT                 Godot binary (default: godot-4 if on
#                         PATH, else godot).
#   SCREENSHOT_TIMEOUT    Seconds to allow each godot run
#                         (default 120).
#
# Default sizes: 1080x2400 (portrait, 20:9 flagship phone) and
# 2400x1080 (the same phone landscape). Both matter here:
# project.godot uses stretch/aspect="expand" from an 880x720
# base, so portrait expands the logical viewport to 880x1955
# (board pinned top-left/centred at desktop size, large empty
# area below, popup form fits without scrolling -- the harness
# then skips the duplicate 04 shot), while landscape keeps
# 720 logical px of height and the popup form genuinely has
# to scroll. Capturing only one orientation would miss the
# other's layout problems.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
TIMEOUT="${SCREENSHOT_TIMEOUT:-120}"
GODOT_BIN="${GODOT:-}"
if [ -z "${GODOT_BIN}" ]; then
    if command -v godot-4 >/dev/null 2>&1; then
        GODOT_BIN=godot-4
    else
        GODOT_BIN=godot
    fi
fi

if [ -n "${SCREENSHOT_SIZE:-}" ]; then
    SIZES=("${SCREENSHOT_SIZE}")
else
    SIZES=(1080x2400 2400x1080)
fi

# No sound card in headless environments: Dummy audio driver is
# passed to godot below; opengl3 keeps it off Vulkan (whose
# device creation can fail in containers, as in the Dockerfile).
godot_run() {
    # godot_run <WxH> <extra args...>
    local size="$1"
    shift
    local w="${size%%x*}"
    local h="${size##*x}"
    case "${size}" in
        *x*) ;;
        *) echo "ERROR: size must look like 1080x2400, got '${size}'" >&2; return 1 ;;
    esac
    case "${w}" in *[!0-9]*|'') echo "ERROR: bad width in size='${size}'" >&2; return 1 ;; esac
    case "${h}" in *[!0-9]*|'') echo "ERROR: bad height in size='${size}'" >&2; return 1 ;; esac
    # Xvfb screen a little larger than the window (window
    # decorations/title in a real display would eat into the
    # client area, so leave headroom).
    local xvfb_w=$((w + 200))
    local xvfb_h=$((h + 200))
    if [ -z "${DISPLAY:-}" ]; then
        if ! command -v xvfb-run >/dev/null 2>&1; then
            echo "ERROR: DISPLAY is unset and xvfb-run was not found" >&2
            return 1
        fi
        timeout "${TIMEOUT}" xvfb-run -a -s "-screen 0 ${xvfb_w}x${xvfb_h}x24" \
            "${GODOT_BIN}" --rendering-driver opengl3 --audio-driver Dummy "$@"
    else
        timeout "${TIMEOUT}" "${GODOT_BIN}" \
            --rendering-driver opengl3 --audio-driver Dummy "$@"
    fi
}

out_dir_for() {
    # out_dir_for <WxH>
    if [ -n "${SCREENSHOT_DIR:-}" ] && [ "${#SIZES[@]}" -eq 1 ]; then
        case "${SCREENSHOT_DIR}" in
            /*) printf '%s\n' "${SCREENSHOT_DIR}" ;;
            *)  printf '%s/%s\n' "${ROOT}" "${SCREENSHOT_DIR}" ;;
        esac
    else
        printf '%s/godot/checkers/screenshots/mobile-%s\n' "${ROOT}" "$1"
    fi
}

echo "==> Building the CheckersCore + FirebaseAuth extensions"
cargo build --manifest-path "${ROOT}/rust/checkers/checkers_godot/Cargo.toml"
cargo build --manifest-path "${ROOT}/rust/firebase/auth_godot/Cargo.toml"

echo "==> Importing godot/checkers (registers the extension)"
# The import run's window size is irrelevant; reuse the first size.
godot_run "${SIZES[0]}" --import --path "${ROOT}/godot/checkers"

for size in "${SIZES[@]}"; do
    w="${size%%x*}"
    h="${size##*x}"
    out_abs="$(out_dir_for "${size}")"
    mkdir -p "${out_abs}"

    echo "==> Capturing ${size} screenshots -> ${out_abs}"
    rm -f "${out_abs}"/*.png
    # The harness saves via res:// paths inside the project
    # (bare absolute paths outside it are unreliable from a
    # running game); convert and enforce that here.
    case "${out_abs}" in
        "${ROOT}/godot/checkers"/*)
            harness_dir="res://${out_abs#"${ROOT}/godot/checkers"/}" ;;
        *)
            echo "ERROR: SCREENSHOT_DIR must be inside godot/checkers/, got '${out_abs}'" >&2
            echo "       (unset SCREENSHOT_DIR for the default screenshots/mobile-<size>/)" >&2
            exit 1 ;;
    esac
    # The harness reads CHECKERS_SCREENSHOT_SIZE/DIR from the
    # environment (mirroring the ggez GGEZ_SCREENSHOT pattern):
    # user args after "--" are not reliably delivered when a
    # scene is passed positionally. They are passed too, as a
    # harmless fallback.
    CHECKERS_SCREENSHOT_SIZE="${size}" CHECKERS_SCREENSHOT_DIR="${harness_dir}" \
    godot_run "${size}" \
        --resolution "${size}" \
        --path "${ROOT}/godot/checkers" \
        "res://tools/capture_mobile_screenshots.tscn" \
        --"--screenshot-size=${size}" "--screenshot-dir=${harness_dir}"

    # Verify: every shot the harness promises. 04 is optional
    # (skipped when the form fits without scrolling, e.g.
    # portrait) but must be the right size when present.
    echo "==> Verifying ${size} captures"
    fail=0
    for name in 01-start-menu 02-local-game 03-online-popup \
                04-online-popup-sign-in 05-online-popup-sign-up; do
        png="${out_abs}/${name}.png"
        if [ ! -s "${png}" ]; then
            if [ "${name}" = "04-online-popup-sign-in" ]; then
                echo "    (skipped ${name}.png -- form fits without scrolling at ${size})"
                continue
            fi
            echo "ERROR: ${png} was not created or is empty" >&2
            fail=1
            continue
        fi
        dims="$(file "${png}" | sed -n 's/.* \([0-9][0-9]* x [0-9][0-9]*\).*/\1/p')"
        if [ "${dims}" != "${w} x ${h}" ]; then
            echo "ERROR: ${png} is ${dims:-unknown}, expected ${w} x ${h}" >&2
            fail=1
        fi
        ls -lh "${png}"
    done
    if [ "${fail}" -ne 0 ]; then
        exit 1
    fi
done
echo "==> Done: mobile screenshots captured for: ${SIZES[*]}"
