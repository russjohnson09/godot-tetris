#!/usr/bin/env bash
# Shared functions for opencode-implement.sh and opencode-review.sh.
# The bulk logic lives in the Rust `script-tools` binary (see
# rust/script-tools/README.md); these functions keep the original
# interface and delegate.
# Source this file: source "$(dirname "${BASH_SOURCE[0]}")/opencode-common.sh"

set -euo pipefail

SLACK_THREAD_TS=""

# Common setup functions
repo_root=$(git rev-parse --show-toplevel)

# Invoke the Rust script-tools binary.  cargo builds once and is
# quiet afterwards, so repeated calls are cheap.
run_script_tools() {
    cargo run -q --manifest-path "$repo_root/rust/script-tools/Cargo.toml" \
        --bin script-tools -- "$@"
}

send_slack_message() {
    local text=$1
    printf '%s\n' "$text"
    bash "$repo_root/scripts/send-slack-message" "$text"
}

setup_git_config() {
    run_script_tools setup-git-config >/dev/null
}

# Print the key's current usage counters (remaining free requests,
# all-time credit usage and BYOK usage, in USD).  run_opencode_safely
# snapshots the same counters either side of a run and reports the
# delta as the run's actual cost; see docs/OPENROUTER_SESSION_COST.MD.
openrouter_key_usage() {
    run_script_tools openrouter-key-usage
}

# Print the hypothetical cost of recorded model use if free models
# were not used (stats token use x live OpenRouter catalog pricing).
# run_opencode_safely snapshots stats around a run and reports the
# delta automatically; see docs/OPENROUTER_HYPOTHETICAL_COST.MD.
# Usage: openrouter_hypothetical_cost [BEFORE_JSON AFTER_JSON]
openrouter_hypothetical_cost() {
    run_script_tools openrouter-hypothetical-cost "$@"
}

check_openrouter_quota() {
    local remaining
    # Best-effort: do not abort the run when OpenRouter API key is unset.
    if ! remaining=$(run_script_tools openrouter-remaining 2>/dev/null); then
        send_slack_message "OpenRouter quota check skipped (key not configured)"
        return 0
    fi
    if (( remaining > 0 )); then
        send_slack_message "Open router has $remaining requests left today"
    else
        send_slack_message "Openrouter free model exhausted, fallback should be in place for this"
    fi
}

print_hours_til_midnight() {
    run_script_tools print-hours-til-midnight
}

opencode_stats() {
    run_script_tools opencode-stats
}

# Generic run_opencode_safely wrapper; the retry/heartbeat policy
# lives in the Rust binary (see rust/script-tools/src/opencode.rs).
# Usage: run_opencode_safely "config_file" "prompt" "action_name"
run_opencode_safely() {
    local config_file=$1
    local prompt=$2
    local action_name=$3
    run_script_tools run-opencode-safely "$config_file" "$prompt" "$action_name"
}
