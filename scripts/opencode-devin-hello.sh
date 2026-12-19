#!/usr/bin/env bash
# Hello-world smoke test for the Devin provider config
# (.github/opencode-devin.jsonc). Runs a trivial prompt through
# devin/swe-2-flash via @cognitionai/opencode-devin.
#
# Requires:
#   - opencode installed (npm install -g @opencode/cli)
#   - @cognitionai/opencode-devin plugin added once (opencode plugin add @cognitionai/opencode-devin)
#   - DEVIN_API_KEY set in the environment
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

if [[ -z "${DEVIN_API_KEY:-}" ]]; then
    echo "error: DEVIN_API_KEY is not set" >&2
    exit 1
fi

export OPENCODE_CONFIG="$repo_root/.github/opencode-devin.jsonc"

opencode run --print-logs --log-level debug "say hello"
