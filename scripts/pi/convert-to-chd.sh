#!/usr/bin/env bash
#
# convert-to-chd.sh — batch-convert PSX .cue/.bin disc images to .chd for
# RetroArch, automatically grouping multi-disc games into .m3u playlists.
#
# Converts with `chdman createcd` and verifies with `chdman verify` before
# ever touching the originals. Originals are only removed when --delete is
# passed, and only after a successful verify.
#
# Multi-disc grouping: files sharing a base name and differing only in a
# trailing disc marker are treated as one game, e.g.
#   "Final Fantasy VII (USA) (Disc 1).cue"
#   "Final Fantasy VII (USA) (Disc 2).cue"
#   "Final Fantasy VII (USA) (Disc 3).cue"
# Recognized markers: Disc/Disk/CD + number (Arabic or Roman), optionally
# wrapped in parentheses, optionally "Disc 1 of 3", e.g. " - Disc 1",
# " (Disc 2)", " (Disk II)", "CD1". The marker must be at the end of the
# filename. Multi-disc games get a "<base>.m3u" playlist listing the .chd
# files in disc order (RetroArch/PCSX-ReARMed use it for disc swapping).
#
# Usage:
#   ./scripts/pi/convert-to-chd.sh --dir /path/to/psx/games        # convert everything
#   ./scripts/pi/convert-to-chd.sh --dir /path --dry-run           # show what would happen
#   ./scripts/pi/convert-to-chd.sh --dir /path --delete            # delete originals after verify
#   ./scripts/pi/convert-to-chd.sh --dir /path --force             # reconvert existing .chd
#
# Requirements: chdman (Debian/Raspberry Pi OS: `sudo apt install mame-tools`).

set -euo pipefail

GAME_DIR=""
DO_DELETE=0
FORCE=0
DRY_RUN=0

usage() {
    cat <<'EOF'
convert-to-chd.sh — convert PSX .cue/.bin images to CHD for RetroArch

Multi-disc games are detected automatically and get an .m3u playlist.

Options:
  -d, --dir DIR   games directory to scan (default: current directory)
  --delete        delete original .cue/.bin files after chdman verify passes
  -f, --force     reconvert even if the .chd already exists
  -n, --dry-run   print what would happen without converting anything
  -h, --help      show this help

Examples:
  ./scripts/pi/convert-to-chd.sh --dir ~/roms/psx --dry-run
  ./scripts/pi/convert-to-chd.sh --dir ~/roms/psx --delete
EOF
}

while (($#)); do
    case "$1" in
        -d|--dir)     GAME_DIR="${2:?--dir requires a value}"; shift 2 ;;
        --delete)     DO_DELETE=1; shift ;;
        -f|--force)   FORCE=1; shift ;;
        -n|--dry-run) DRY_RUN=1; shift ;;
        -h|--help)    usage; exit 0 ;;
        *) echo "error: unknown option: $1" >&2; usage >&2; exit 1 ;;
    esac
done

# --- helpers ---------------------------------------------------------------

# Strip a trailing disc marker (" (Disc 1)", " - Disc 2 of 3", "CD1", "(Disk II)").
disc_base() {
    sed -E 's/[[:space:]_-]*\(?(Disc|Disk|CD)[[:space:]_-]*([0-9]+|[IVX]+)([[:space:]_-]*of[[:space:]_-]*[0-9]+)?\)?[[:space:]_-]*$//I' <<<"$1"
}

# Extract the disc number (Arabic or Roman) from a name; empty if none.
disc_num() {
    local n
    n=$(sed -n -E 's/^.*[[:space:]_-]*\(?(Disc|Disk|CD)[[:space:]_-]*([0-9]+|[IVX]+).*$/\2/ip' <<<"$1")
    [[ -n "$n" ]] || return 0
    if [[ "$n" =~ ^[0-9]+$ ]]; then
        echo "$((10#$n))"
    else
        case "$n" in
            I)   echo 1  ;; II)  echo 2  ;; III) echo 3  ;; IV) echo 4 ;;
            V)   echo 5  ;; VI)  echo 6  ;; VII) echo 7  ;; VIII) echo 8 ;;
            IX)  echo 9  ;; X)   echo 10 ;;
            *)   echo 999 ;;  # unknown roman numeral — sorts last
        esac
    fi
}

# List the image files referenced by a .cue (FILE "..." BINARY lines).
get_bin_files() {
    sed -n -E \
        -e 's/^[[:space:]]*FILE[[:space:]]+"([^"]+)"[[:space:]]+[A-Za-z]+[[:space:]]*$/\1/Ip' \
        -e 's/^[[:space:]]*FILE[[:space:]]+([^"[:space:]]+)[[:space:]]+[A-Za-z]+[[:space:]]*$/\1/Ip' \
        "$1"
}

# Print a byte count as human-readable.
human() {
    local b=$1
    if (( b >= 1073741824 )); then awk "BEGIN{printf \"%.1f GiB\", $b/1073741824}"
    elif (( b >= 1048576 )); then awk "BEGIN{printf \"%.1f MiB\", $b/1048576}"
    elif (( b >= 1024 )); then awk "BEGIN{printf \"%.1f KiB\", $b/1024}"
    else echo "${b} B"; fi
}

# Delete the .cue and every image it references. Only called after a
# successful `chdman verify`.
delete_originals() {
    local cue=$1 d f
    d=$(dirname "$cue")
    while IFS= read -r f; do
        [[ "$f" != /* ]] && f="$d/$f"
        if [[ -f "$f" ]]; then
            rm -f "$f"
            DELETED=1
            echo "      DELETED $f"
        fi
    done < <(get_bin_files "$cue")
    rm -f "$cue"
    DELETED=1
    echo "      DELETED $cue"
}

# Convert one cue. Returns 0 on success (or already done), 1 on failure,
# 2 if skipped because the .chd already exists.
convert_one() {
    local idx=$1 cue="${cues[$idx]}" chd="${stems[$idx]}.chd"

    if [[ -f "$chd" && "$FORCE" -eq 0 ]]; then
        echo "SKIP  $chd (exists; use --force to reconvert)"
        return 2
    fi

    echo "CONV  $cue"
    if [[ "$DRY_RUN" -eq 1 ]]; then
        echo "      -> $chd"
        return 0
    fi

    local opts=() log
    [[ "$FORCE" -eq 1 ]] && opts+=(-f)
    log=$(mktemp "${TMPDIR:-/tmp}/chdconv.XXXXXX")

    if ! chdman createcd "${opts[@]}" -i "$cue" -o "$chd" >"$log" 2>&1; then
        echo "      FAILED: chdman createcd (missing .bin referenced by the .cue?)"
        tail -n 8 "$log"
        rm -f "$log"
        return 1
    fi
    if ! chdman verify -i "$chd" >"$log" 2>&1; then
        echo "      FAILED: chdman verify — broken output removed"
        tail -n 8 "$log"
        rm -f "$log" "$chd"
        return 1
    fi
    rm -f "$log"

    local chd_size orig_size=0 f
    chd_size=$(stat -c %s "$chd")
    while IFS= read -r f; do
        [[ "$f" != /* ]] && f="$(dirname "$cue")/$f"
        [[ -f "$f" ]] && orig_size=$((orig_size + $(stat -c %s "$f")))
    done < <(get_bin_files "$cue")

    if (( orig_size > 0 && chd_size < orig_size )); then
        echo "      OK   $(human "$chd_size") vs $(human "$orig_size") original (~$((100 - chd_size * 100 / orig_size))% smaller)"
    else
        echo "      OK   $(human "$chd_size")"
    fi

    if [[ "$DO_DELETE" -eq 1 ]]; then
        delete_originals "$cue"
    fi
    return 0
}

# Write an .m3u playlist for a multi-disc game.
write_m3u() {
    local m3u=$1; shift
    if [[ "$DRY_RUN" -eq 1 ]]; then
        echo "M3U   $m3u"
        for f in "$@"; do echo "        $f"; done
        return 0
    fi
    printf '%s\n' "$@" >"$m3u"
    echo "M3U   $m3u ($# discs)"
}

# --- main ------------------------------------------------------------------

if [[ "$DRY_RUN" -eq 0 ]] && ! command -v chdman >/dev/null 2>&1; then
    echo "error: chdman not found. Install it with: sudo apt install mame-tools" >&2
    exit 1
fi

GAME_DIR=${GAME_DIR:-$PWD}
GAME_DIR=$(realpath -m "$GAME_DIR")
if [[ ! -d "$GAME_DIR" ]]; then
    echo "error: not a directory: $GAME_DIR" >&2
    exit 1
fi

echo "Scanning $GAME_DIR ..."
if [[ "$DO_DELETE" -eq 1 ]]; then
    echo "WARNING: --delete enabled — original .cue/.bin files will be removed only after chdman verify passes."
fi

mapfile -d '' cues < <(find "$GAME_DIR" -type f -iname '*.cue' -print0 | sort -z)
if (( ${#cues[@]} == 0 )); then
    echo "No .cue files found under $GAME_DIR."
    exit 0
fi

# Collect per-file metadata: dir, base name, disc-stripped base, disc number.
declare -a dirs names bases nums stems
for cue in "${cues[@]}"; do
    stem="${cue%.*}"
    dirs+=("$(dirname "$cue")")
    names+=("$(basename "$stem")")
    bases+=("$(disc_base "$(basename "$stem")")")
    nums+=("$(disc_num "$(basename "$stem")")")
    stems+=("$stem")
done

# Unique group keys (directory + disc-stripped base), in first-seen order.
declare -a keys
declare -A seen
for ((i = 0; i < ${#cues[@]}; i++)); do
    key="${dirs[$i]}|${bases[$i]}"
    if [[ -z "${seen[$key]:-}" ]]; then
        seen[$key]=1
        keys+=("$key")
    fi
done

ok=0
skipped=0
failed=0
DELETED=0

for key in "${keys[@]}"; do
    d="${key%%|*}"
    base="${key#*|}"

    # Members of this group, sorted by disc number then name.
    members=()
    sorted=()
    for ((i = 0; i < ${#cues[@]}; i++)); do
        [[ "${dirs[$i]}|${bases[$i]}" == "$key" ]] && members+=("$i")
    done
    while IFS=$'\t' read -r _ _ idx; do
        sorted+=("$idx")
    done < <(
        for i in "${members[@]}"; do
            printf '%010d\t%s\t%s\n' "${nums[$i]:-999}" "${names[$i]}" "$i"
        done | sort -t$'\t' -k1,1 -k2,2
    )

    fails=0
    for idx in "${sorted[@]}"; do
        if convert_one "$idx"; then
            rc=0
        else
            rc=$?
        fi
        case $rc in
            0) ok=$((ok + 1)) ;;
            2) skipped=$((skipped + 1)) ;;
            *) fails=$((fails + 1)) ;;
        esac
    done

    if (( ${#sorted[@]} >= 2 && fails == 0 )); then
        entries=()
        for idx in "${sorted[@]}"; do
            entries+=("$(basename "${stems[$idx]}.chd")")
        done
        write_m3u "$d/$base.m3u" "${entries[@]}"
    elif (( ${#sorted[@]} >= 2 )); then
        echo "WARN  $base.m3u not written — some discs failed"
    fi
done

echo
echo "Done: $ok converted, $skipped skipped, $failed failed (${#cues[@]} .cue files)."
if [[ "$DELETED" -eq 1 ]]; then
    echo "Originals were deleted after verification (--delete)."
fi
if [[ "$DRY_RUN" -eq 1 ]]; then
    echo "Dry run — nothing was converted or deleted."
fi