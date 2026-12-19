# OpenRouter Hypothetical Cost

This document describes how the **hypothetical cost** is computed: the cost of recorded model use if free models had not been used, i.e., how much those model calls would have cost at their paid twin / reference model prices.

## Definition

```text
hypothetical_cost = sum over model calls of (token usage) × (paid price for that model)
```

Free models (models with `:free` suffix or free-tier status) have no paid cost; their hypothetical cost is 0.

## Model Selection

For each recorded model name:

- If the model has a paid twin in the OpenRouter catalog, use that twin's price.
- If the model has no paid twin, use the **paid reference model** (default `deepseek/deepseek-chat-v3.1`).
- Models with no catalog entry: cost 0 (cannot compute).

## Input

The command:

```bash
openrouter-hypothetical-cost [BEFORE_JSON AFTER_JSON]
```

Arguments:
- `BEFORE_JSON` — JSON snapshot of `opencode stats --all --json` before the run.
- `AFTER_JSON` — JSON snapshot after the run.

The function computes the token-usage delta (AFTER minus BEFORE) and multiplies by the selected model's price per token.

## Output

A Slack report line:

```text
OpenRouter hypothetical cost this run (if free models were not used): $X total (credit: $Y, BYOK: $Z)
```

If the cost cannot be computed (missing snapshots or no catalog data), report:

```text
OpenRouter hypothetical cost could not be computed
```

## Usage

```bash
# Snapshot before and after a run, then compute:
opencode stats --all --json > /tmp/before.json
# ... run opencode ...
opencode stats --all --json > /tmp/after.json
openrouter_hypothetical_cost /tmp/before.json /tmp/after.json
```

## Related Docs

- `docs/OPENROUTER_SESSION_COST.MD` — actual OpenRouter key usage/cost
- `docs/OPENROUTER_BILLING_TAG.MD` — billing tag for OpenCode runs
- `rust/script-tools/README.md` — command reference for `openrouter-hypothetical-cost`
- `rust/script-tools/src/hypothetical.rs` — implementation

## References

- OpenRouter API: https://openrouter.ai/docs/api-reference
- Pricing: https://openrouter.ai/pricing
