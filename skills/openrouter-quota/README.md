# Skill: openrouter-quota — Check OpenRouter free request limit

## Overview

Checks and reports the **current free request quota** for the OpenRouter API (`openrouter.ai`), including remaining free requests for today and whether free models are exhausted. This wraps the existing OpenCode helper functions `check_openrouter_quota`, `openrouter-key-usage`, and `openrouter-remaining` from `scripts/opencode-common.sh`.

## How it works

The underlying Rust tooling (`rust/script-tools`) exposes three commands:

| Command | What it does |
|---|---|
| `openrouter-remaining` | Fetches the number of **free requests remaining** today via `GET https://openrouter.ai/api/v1/key`. Returns remaining count. |
| `openrouter-key-usage` | Prints current key usage counters: `usage`, `byok_usage`, and all-time credit usage. |
| `openrouter-hypothetical-cost BEFORE_JSON AFTER_JSON` | Estimates out-of-pocket cost if free models were not used (stats token use × live catalog pricing). |

The convenience wrapper `check_openrouter_quota` (in `scripts/opencode-common.sh`) best-effort checks these around a run; it skips gracefully when no `OPENROUTER_API_KEY` is set.

### Steps

1. Ensure the OpenRouter API key is configured (`OPENROUTER_API_KEY` env var or CLI flag).
2. Run one of the following:
   - **Quickest**: `bash scripts/opencode-common.sh` → `check_openrouter_quota`.
   - **Rust binaries**: `cargo run --manifest-path rust/script-tools/Cargo.toml --bin script-tools -- openrouter-remaining`.
3. Review the output messages sent to Slack via `send_slack_message`.

## Output examples

- **Key not configured**:
  ```
  OpenRouter quota check skipped (key not configured)
  ```
- **Remaining free requests today**:
  ```
  Open router has N requests left today
  ```
- **Free model exhausted**:
  ```
  Openrouter free model exhausted, fallback should be in place for this
  ```

## Related commands

```sh
# Quota check (best-effort, skips if key unset)
bash scripts/opencode-common.sh check_openrouter_quota

# Key usage counters
bash scripts/opencode-common.sh openrouter-key-usage

# Hypothetical paid cost (BEFORE_JSON AFTER_JSON)
bash scripts/opencode-common.sh openrouter_hypothetical_cost

# Remaining free requests (raw Rust command)
cargo run --manifest-path rust/script-tools/Cargo.toml --bin script-tools -- openrouter-remaining
```

## Notes

- Best-effort only: if the OpenRouter API key is unset, the check returns without error.
- Results are reported as Slack messages; they do not block execution.
- For detailed per-model pricing, see `docs/OPENROUTER_HYPOTHETICAL_COST.MD`.
