#!/usr/bin/env bash
# Hello-world smoke test for the Devin provider config
# (.github/opencode-devin.jsonc). Runs a trivial prompt through
# devin/swe-2-flash via @cognitionai/opencode-devin.
#
# Note: opencode v2 ignores OPENCODE_CONFIG (known regression,
# anomalyco/opencode#48853). OPENCODE_CONFIG_DIR still works, so we
# stage the config as <tmpdir>/opencode.jsonc and point there.
#
# Requires:
#   - opencode installed (npm install -g @opencode/cli)
#   - DEVIN_API_KEY set in the environment
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

if [[ -z "${DEVIN_API_KEY:-}" ]]; then
    echo "error: DEVIN_API_KEY is not set" >&2
    exit 1
fi

config_dir="$(mktemp -d)"
trap 'rm -rf "$config_dir"' EXIT
cp "$repo_root/.github/opencode-devin.jsonc" "$config_dir/opencode.jsonc"
# opencode is a native Windows binary; hand it a Windows-style path.
export OPENCODE_CONFIG_DIR="$(cygpath -w "$config_dir" 2>/dev/null || echo "$config_dir")"

opencode plugin add @cognitionai/opencode-devin
opencode run --print-logs --log-level debug "say hello"
