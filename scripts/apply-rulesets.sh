#!/usr/bin/env bash
set -euo pipefail

# Apply the repository rulesets defined as JSON in github/rulesets/.
#
# Each *.json file is a full ruleset payload (name, target, enforcement,
# conditions, rules, bypass_actors) in the shape accepted by
# PUT /repos/{owner}/{repo}/rulesets/{id}. Rulesets are matched to the
# remote by `name`: an existing ruleset with the same name is updated in
# place (PUT), otherwise a new one is created (POST).
#
# Requires: gh CLI authenticated with admin access to the repository.
#
# Usage:
#   ./scripts/apply-rulesets.sh [--dry-run]
#
# Run from anywhere; paths are resolved relative to the repo root.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RULESETS_DIR="$ROOT_DIR/github/rulesets"

DRY_RUN=0
if [[ "${1:-}" == "--dry-run" ]]; then
  DRY_RUN=1
fi

repo="$(gh repo view --json nameWithOwner --jq .nameWithOwner)"

declare -A existing_ids
while IFS=$'\t' read -r id name; do
  existing_ids["$name"]="$id"
done < <(gh api "repos/$repo/rulesets" --jq '.[] | [.id, .name] | @tsv')

shopt -s nullglob
for file in "$RULESETS_DIR"/*.json; do
  name="$(python -c 'import json,sys; print(json.load(open(sys.argv[1]))["name"])' "$file")"

  if [[ -n "${existing_ids[$name]:-}" ]]; then
    id="${existing_ids[$name]}"
    echo "update  $name (ruleset $id)"
    if [[ $DRY_RUN -eq 0 ]]; then
      gh api -X PUT "repos/$repo/rulesets/$id" --input "$file" --jq '.name' >/dev/null
    fi
  else
    echo "create  $name"
    if [[ $DRY_RUN -eq 0 ]]; then
      gh api -X POST "repos/$repo/rulesets" --input "$file" --jq '.name' >/dev/null
    fi
  fi
done

echo "Done."
