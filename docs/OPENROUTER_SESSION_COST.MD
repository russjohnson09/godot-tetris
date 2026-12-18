# OpenRouter Session Cost

This document describes how OpenRouter API costs are tracked and reported for the `openrouter` CLI client and GDExtension (`openrouter_chat`). It is used by `scripts/opencode-common.sh` (`check_openrouter_quota`, `openrouter_key_usage`) and `rust/script-tools/src/opencode.rs`.

## Key Snapshot Fields

A **KeySnapshot** contains the following fields:

| Field | Meaning |
|---|---|
| `label` | Unique identifier of the key (e.g., `sk-or-...6ed`) |
| `limit` | Daily request limit for this key |
| `limit_remaining` | Remaining requests out of the daily limit |
| `usage` | Total credits consumed so far |
| `usage_daily` / `usage_weekly` / `usage_monthly` | Credit consumption over rolling windows |
| `byok_usage` / `byok_usage_daily` / `byok_usage_weekly` / `byok_usage_monthly` | Background-operation (BYOK) usage over windows |

Example from a key response body:

```json
{
  "data": {
    "free_model_daily_requests": { "used": 8, "limit": 50, "remaining": 42 },
    ...
  }
}
```

## Functions

### `session_cost(before: &KeySnapshot, after: &KeySnapshot) -> Option<SessionCost>`

Returns the net credit change between two snapshots:

- `credit_usd = after.usage? - before.usage?`
- `byok_usd = match (before.byok_usage, after.byok_usage) { (Some(b), Some(a)) => a - b, _ => 0.0 }`
- `total_usd = credit_usd + byok_usd`

Example:

```rust
let cost = session_cost(&before, &after).unwrap();
// cost.credit_usd, cost.byok_usd, cost.total_usd
```

Negative deltas (e.g., a key being rotated mid-run) are returned as-is rather than clamped.

### `quota_status(remaining: i32) -> (bool, Option<String>)`

Decides whether OpenRouter quota is available:

```bash
is_available, message = quota_status(remaining)
```

- If `remaining > 0`: `(true, Some("Open router has {} requests left today", remaining))`
- Else: `(false, Some("Openrouter free model exhausted"))`

Used by `opencode-review.sh` and `opencode-implement.sh` to print remaining free-model requests or report exhaustion.

## Billing Tag

The billing tag is defined in `docs/OPENROUTER_BILLING_TAG.MD`. It maps each key's purpose to an internal billing category (e.g., `openrouter_session`, `openrouter_hypothetical_cost`, `openrouter_billings_tag`).

## Hypothetical Cost (Free Models)

If free models were not used, the hypothetical cost can be computed via:

```bash
openrouter-hypothetical-cost [BEFORE_JSON AFTER_JSON]
```

Arguments:
- `BEFORE_JSON` — JSON snapshot before the run (key state).
- `AFTER_JSON` — JSON snapshot after the run (key state).

Output includes total hypothetical USD cost if free models were unavailable.

## Integration with OpenCode

- `scripts/opencode-common.sh` calls `run_script_tools <command>` which invokes the Rust binary `rust/script-tools`.
- `rust/script-tools/src/opencode.rs` wraps the commands above, including `openrouter-key-usage`, `openrouter-remaining`, `openrouter-hypothetical-cost`, and `openrouter-stats`.
- These functions are invoked through `run_opencode_safely` when using results from the Rust binary.

See `docs/OPENROUTER_HYPOTHETICAL_COST.MD` and `docs/OPENROUTER_BILLING_TAG.MD` for full details.
