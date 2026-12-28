#!/usr/bin/env bash
set -euo pipefail

# Stamp the board_games export with the version watermark it should
# display at runtime. CI calls this before Godot export:
#
#   ./scripts/stamp-board-games-version.sh godot/board_games_godot3 "$GITHUB_RUN_NUMBER" "$GITHUB_REF_NAME"
#
# main-branch builds use the same "next patch tag" rule as release.yml,
# plus the workflow run number as build metadata: 1.0.12+75. Other
# branches use dev.<run-number> so their artifacts cannot be mistaken
# for a release build. Windows executable metadata cannot represent
# semver build metadata or letters, so it is stamped separately with a
# numeric four-part version. The checked-in project version remains "dev".

if [[ $# -ne 3 ]]; then
  echo "usage: $0 <project-dir> <run-number> <branch-name>" >&2
  exit 2
fi

project_dir_input="$1"
run_number="$2"
branch_name="$3"

if ! [[ "$run_number" =~ ^[0-9]+$ ]]; then
  echo "run-number must be numeric, got: $run_number" >&2
  exit 2
fi

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ "$project_dir_input" = /* ]]; then
  project_dir="$project_dir_input"
else
  project_dir="$root_dir/$project_dir_input"
fi
project_file="$project_dir/project.godot"
presets_file="$project_dir/export_presets.cfg"

if [[ ! -f "$project_file" ]]; then
  echo "missing project file: $project_file" >&2
  exit 1
fi

cd "$root_dir"
# Export checkouts are shallow by default; fetch the tag refs needed by
# the same latest-tag calculation release.yml performs. Outside a git
# checkout (manual local use) there are no tags to fetch.
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git fetch --tags --depth=1 --force >/dev/null
fi
latest=$(git tag -l 'v[0-9]*.[0-9]*.[0-9]*' --sort=-v:refname 2>/dev/null | head -n1)
if [[ -z "$latest" ]]; then
  next="1.0.0"
else
  IFS=. read -r major minor patch <<< "${latest#v}"
  next="${major}.${minor}.$((patch + 1))"
fi

if [[ "$branch_name" == "main" ]]; then
  version="${next}+${run_number}"
  windows_version="${next}.${run_number}"
else
  version="dev.${run_number}"
  windows_version="0.0.0.${run_number}"
fi

if ! [[ "$version" =~ ^[A-Za-z0-9][A-Za-z0-9.+_-]*$ ]]; then
  echo "version contains characters unsafe for simple config stamping: $version" >&2
  exit 2
fi

sed -i "s|^config/version=.*|config/version=\"${version}\"|" "$project_file"
if [[ -f "$presets_file" ]]; then
  if grep -q '^version/name=' "$presets_file"; then
    sed -i "s|^version/name=.*|version/name=\"${version}\"|" "$presets_file"
  fi
  if grep -q '^application/file_version=' "$presets_file"; then
    sed -i "s|^application/file_version=.*|application/file_version=\"${windows_version}\"|" "$presets_file"
  fi
  if grep -q '^application/product_version=' "$presets_file"; then
    sed -i "s|^application/product_version=.*|application/product_version=\"${windows_version}\"|" "$presets_file"
  fi
fi

echo "$version"
