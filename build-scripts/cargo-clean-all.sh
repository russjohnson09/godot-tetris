#!/usr/bin/env bash
# Reclaim disk by running `cargo clean` for every Rust project under
# rust/ that actually has build artifacts ("where necessary").
#
# Why this exists: this repo has dozens of independent Cargo projects
# under rust/, each with its own target/ directory, so building
# everything duplicates the same dependencies many times over (see
# docs/REDUCE_DUPLICATE_DEPS.MD). This script is the manual escape
# hatch for when the accumulated target/ directories get excessive.
#
# How projects are found:
#   Every Cargo.toml under the scan directory is asked for its
#   workspace root and target directory via
#   `cargo metadata --offline --no-deps` (authoritative: it handles
#   workspaces, member crates such as core//app//gui/, virtual
#   manifests, and CARGO_TARGET_DIR / .cargo/config target dirs).
#   Each distinct workspace root is cleaned at most once — member
#   crates share the root's target directory, so cleaning per-crate
#   would be redundant. If `cargo metadata` fails for a manifest,
#   the script falls back to the nearest ancestor Cargo.toml that
#   declares [workspace] (or the crate's own directory), with the
#   conventional <root>/target directory.
#
# Projects whose target directory does not exist are skipped
# (nothing to clean). A failure cleaning one project is reported
# and remembered, the remaining projects are still attempted, and
# the script exits non-zero at the end if anything failed.
#
# Usage:
#   build-scripts/cargo-clean-all.sh [--dry-run] [SCAN_DIR]
#
#   SCAN_DIR   Directory to scan for Cargo.toml files
#              (default: <repo>/rust)
#   --dry-run  List what would be cleaned (with sizes); delete nothing
#   --help     Show this help
#
# Examples:
#   build-scripts/cargo-clean-all.sh --dry-run
#   build-scripts/cargo-clean-all.sh

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCAN_DIR="${ROOT}/rust"
DRY_RUN=0

usage() {
    cat <<'EOF'
Usage: cargo-clean-all.sh [--dry-run] [SCAN_DIR]

Run `cargo clean` for every distinct Cargo workspace found under
SCAN_DIR (default: <repo>/rust) that has a target directory.
Workspace member crates share their root's target directory and are
cleaned once, via the root.

  --dry-run, -n   List what would be cleaned (with sizes); delete nothing
  --help, -h      Show this help
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --dry-run | -n)
            DRY_RUN=1
            ;;
        --help | -h)
            usage
            exit 0
            ;;
        --)
            shift
            break
            ;;
        -*)
            echo "ERROR: unknown option '$1'" >&2
            usage >&2
            exit 2
            ;;
        *)
            SCAN_DIR="$1"
            ;;
    esac
    shift
done
if [ "$#" -gt 0 ]; then
    SCAN_DIR="$1"
fi

if ! command -v cargo >/dev/null 2>&1; then
    echo "ERROR: cargo not found on PATH" >&2
    exit 1
fi
if [ ! -d "${SCAN_DIR}" ]; then
    echo "ERROR: scan directory not found: ${SCAN_DIR}" >&2
    exit 1
fi
# Canonicalise so workspace-root comparisons and display are stable.
SCAN_DIR="$(cd "${SCAN_DIR}" && pwd)"

# First "<field>":"<value>" string field in a cargo metadata JSON blob.
json_field() {
    local json="$1" field="$2"
    printf '%s' "${json}" \
        | grep -o "\"${field}\"[[:space:]]*:[[:space:]]*\"[^\"]*\"" \
        | head -n 1 \
        | sed -E 's/.*:[[:space:]]*"([^"]*)"/\1/' || true
}

# Fallback workspace root for a manifest directory: the nearest
# ancestor (including itself, up to the scan dir) whose Cargo.toml
# declares [workspace], else the directory itself.
fallback_root() {
    local dir="$1"
    while :; do
        if [ -f "${dir}/Cargo.toml" ] \
            && grep -q '^\[workspace\]' "${dir}/Cargo.toml" 2>/dev/null; then
            printf '%s\n' "${dir}"
            return
        fi
        if [ "${dir}" = "${SCAN_DIR}" ]; then
            printf '%s\n' "$1"
            return
        fi
        parent="$(dirname "${dir}")"
        if [ "${parent}" = "${dir}" ]; then
            printf '%s\n' "$1"
            return
        fi
        dir="${parent}"
    done
}

# Human-readable size for a KiB count.
human_size() {
    awk -v kb="$1" 'BEGIN {
        if (kb >= 1048576)      printf "%.1f GiB", kb / 1048576
        else if (kb >= 1024)    printf "%.1f MiB", kb / 1024
        else                    printf "%d KiB", kb
    }'
}

seen_roots=""
cleaned=0
skipped=0
failures=0
total_kb=0

while IFS= read -r -d '' manifest; do
    dir="$(dirname "${manifest}")"
    ws_root=""
    target_dir=""

    metadata="$(cargo metadata --offline --no-deps --format-version 1 \
        --manifest-path "${manifest}" 2>/dev/null || true)"
    if [ -n "${metadata}" ]; then
        ws_root="$(json_field "${metadata}" workspace_root)"
        target_dir="$(json_field "${metadata}" target_directory)"
    fi
    if [ -z "${ws_root}" ]; then
        ws_root="$(fallback_root "${dir}")"
    fi
    if [ -z "${target_dir}" ]; then
        if [ -n "${CARGO_TARGET_DIR:-}" ]; then
            target_dir="${CARGO_TARGET_DIR}"
        else
            target_dir="${ws_root}/target"
        fi
    fi

    # Canonicalise the workspace root: `cargo metadata` can report the
    # same directory in different spellings (e.g. "D:\\..." vs
    # "/d/..."), which would defeat the dedup below and double-count
    # sizes in the summary.
    if [ -d "${ws_root}" ]; then
        ws_root="$(cd "${ws_root}" && pwd)"
    fi

    # Each distinct workspace root (hence target directory) once.
    case $'\n'"${seen_roots}"$'\n' in
        *$'\n'"${ws_root}"$'\n'*) continue ;;
    esac
    seen_roots="${seen_roots}"$'\n'"${ws_root}"

    if [ ! -d "${target_dir}" ]; then
        echo "skip    ${ws_root} (no target directory)"
        skipped=$((skipped + 1))
        continue
    fi

    size_kb="$(du -sk "${target_dir}" 2>/dev/null | awk '{print $1}')"
    if [ -z "${size_kb}" ]; then
        size_kb=0
    fi

    if [ "${DRY_RUN}" -eq 1 ]; then
        echo "would clean ${ws_root} ($(human_size "${size_kb}") at ${target_dir})"
        cleaned=$((cleaned + 1))
        total_kb=$((total_kb + size_kb))
        continue
    fi

    echo "clean   ${ws_root} ($(human_size "${size_kb}"))"
    if cargo clean --manifest-path "${ws_root}/Cargo.toml"; then
        cleaned=$((cleaned + 1))
        total_kb=$((total_kb + size_kb))
    else
        echo "ERROR: cargo clean failed for ${ws_root}" >&2
        failures=$((failures + 1))
    fi
done < <(find "${SCAN_DIR}" -name Cargo.toml -print0 | sort -z)

if [ "${DRY_RUN}" -eq 1 ]; then
    echo "==> Dry run: ${cleaned} workspace(s) would be cleaned, \
$(human_size "${total_kb}") total; ${skipped} skipped (no target directory)"
else
    echo "==> Done: cleaned ${cleaned} workspace(s), \
$(human_size "${total_kb}") reclaimed; ${skipped} skipped (no target directory)"
fi

if [ "${failures}" -gt 0 ]; then
    echo "ERROR: ${failures} workspace(s) failed to clean" >&2
    exit 1
fi
