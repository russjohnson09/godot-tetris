# Cost Estimate Research for Non-Free OpenRouter Models

## Goal

Provide an out-of-pocket cost estimate for using non-free OpenRouter models, based on:
- Unique tag (per flow) to isolate pricing
- Input token count
- Output token count
- Total request count
- Model-specific pricing (prompt/completion rates)
- Any applicable discounts or service tiers

## How to Pull Pricing Data

### 1. Get Model Pricing Information

OpenRouter provides pricing details via the **Model Information API**:

```
GET https://openrouter.ai/api/v1/models
```

The response includes a `pricing` object for each model slug, e.g.:

```json
{
  "model": "meta-llama/llama-3.3-70b-instruct",
  "pricing": {
    "prompt": 0.000008,   // $ per 1,000 input tokens
    "completion": 0.00004, // $ per 1,000 output tokens
    "web_search": 0.01,
    "input_cache_read": 0.0000004,
    "input_cache_write": 0.00001,
    "overrides": {
      "min_prompt_tokens": 272000,
      "prompt": 0.000016,
      "completion": 0.00006,
      "input_cache_read": 0.0000008,
      "input_cache_write": 0.00002
    }
  }
}
```

### 2. Use `provider.sort` and `max_price` for Cost Control

When you want to limit costs for a specific request, you can:

- **Sort by price** (`"price"`): ensures cheapest providers are used first.
- **Set a maximum price** (`max_price` field in the `provider` object):
  ```json
  "provider": {
    "max_price": {
      "prompt": 0.00001,
      "completion": 0.00002
    }
  }
  ```
  The request will be rejected if no provider meets the price ceiling.

- **Use the `:floor` shortcut** to automatically sort by price and enable flex-tier endpoints:
  ```
  model: meta-llama/llama-3.3-70b-instruct:floor
  ```
  This is equivalent to `provider.sort: "price"` plus flex-tier eligibility.

### 3. Tagging for Accurate Breakdown

The GitHub workflow already includes a unique tag via `OPENCODE_OPENROUTER_TAG`. The pricing breakdown in OpenRouter's UI groups by this tag, so all requests made under the same tag will be summed together.

### 4. Compute Out-of-Pocket Cost

**Formula**:

```
Total Cost = (Input Tokens / 1000) * Prompt Rate
          + (Output Tokens / 1000) * Completion Rate
          + (Requests * 0)   // Requests themselves have no per-request fee
```

- **Input Tokens**: count of tokens in the request body (including system messages if any).
- **Output Tokens**: tokens in the model response (excluding prompt tokens).
- **Prompt Rate**: price per 1,000 input tokens (from model `pricing.prompt`).
- **Completion Rate**: price per 1,000 output tokens (from model `pricing.completion`).

**Example** (hypothetical):
- 5,000 input tokens
- 15,000 output tokens
- Using `meta-llama/llama-3.3-70b-instruct` (pricing: prompt $0.000008 / 1k, completion $0.00004 / 1k)

```
Prompt cost  = (5,000 / 1,000) * $0.000008 = $0.04
Completion cost = (15,000 / 1,000) * $0.00004 = $0.60
Total = $0.64 per request
```

If the workflow runs 100 such requests, total out-of-pocket cost = $64.00.

### 5. Using the `openrouter-remaining` Helper

The `openrouter-remaining` subcommand (exposed via `scripts/opencode-common.sh`) returns the number of free requests left for the day. This can be used to:

- Estimate how many free requests remain before hitting the quota.
- Calculate expected cost for the remaining paid requests (if you know average token usage per request).

Example usage:
```bash
remaining=$(cargo run -q --manifest-path rust/script-tools/Cargo.toml --bin script-tools -- openrouter-remaining)
echo "Requests left: $remaining"
```

### 6. Additional Cost‑Saving Techniques

| Technique | Description |
|-----------|-------------|
| **`:nitro` shortcut** | Append `:nitro` to the model slug to prioritize throughput (higher performance) while still using default pricing. |
| **`:floor` shortcut** | Append `:floor` to enable price‑sorted routing and flex‑tier eligibility, useful for cost‑conscious workloads. |
| **`preferred_min_throughput` / `preferred_max_latency`** | Set percentile thresholds to bias toward providers that meet performance SLAs, potentially avoiding expensive high‑latency providers. |
| **`only` / `ignore` provider lists** | Restrict the pool to providers you know have the best price/performance ratio for your use case. |

## How to Use This Research

1. **Identify the tag** used by your workflow (e.g., `godot-tetris opencode implement` from `OPENCODE_OPENROUTER_TAG`).
2. **Query the model pricing** via the `/api/v1/models` endpoint (or use the SDKs – see the TypeScript, Python, Go, and Go SDK docs for client‑side helpers).
3. **Log token counts** in your own instrumentation (e.g., add a small middleware in your app that records `input_tokens` and `output_tokens`).
4. **Apply cost controls** (`max_price`, `:floor`, `:nitro`) in your request payload to keep spend predictable.
5. **Summarize** total cost per tag in your monthly reporting – OpenRouter’s Activity page already provides per‑tag analytics.

## Actual cost after the fact

This document forecasts what a non-free run *would* cost from token
counts × catalog prices. For a run that has already happened, the
actual billed amount is now pulled automatically at the end of the
run (all-time key `usage` delta from `GET /api/v1/key`, posted to
Slack) — see `docs/OPENROUTER_SESSION_COST.MD`. The token×price
estimate is likewise now computed automatically on the finished
run's own stats diff (with `:free` models resolved to their paid
twins, and a reference model for `openrouter/free`) and posted
next to the actuals — see `docs/OPENROUTER_HYPOTHETICAL_COST.MD`.
Note the example rates above are mislabelled "per 1,000 tokens":
in the live catalog `pricing.prompt`/`pricing.completion` are USD
**per token** (e.g. `0.00000025` = $0.25 per million). Use the
estimate before switching models, the actuals after.

## References

- Model pricing fields: https://openrouter.ai/docs/client-sdks/typescript/sdks/models/README.md
- Provider sorting & price controls: https://openrouter.ai/docs/guides/features/provider-routing.md#provider-sorting
- `:floor` and `:nitro` shortcuts: https://openrouter.ai/docs/guides/routing/model-variants/floor.md and https://openrouter.ai/docs/guides/routing/model-variants/nitro.md
- OpenRouter pricing overview: https://openrouter.ai/docs/faq.md#how-are-rate-limits-calculated
- Activity analytics (per‑tag breakdown): https://openrouter.ai/apps