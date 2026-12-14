# Hypothetical OpenRouter cost of a run ("what if free models were not used")

At the end of every `run_opencode_safely` run (implement and review
share it), right after the actual billed cost line (see
`docs/OPENROUTER_SESSION_COST.MD`), the runner now also posts what
the same run **would have cost out of pocket if free models had not
been used**:

```
OpenRouter hypothetical cost this run (if free models were not used): $1.977698 total (prompt $0.084334 + completion $0.110389 + cache-read $1.782975 + cache-write $0.000000; 341145 input + 116972 completion (incl. 44465 reasoning) + 14293040 cache-read + 0 cache-write tokens over 160 steps; priced as: openrouter/free -> deepseek/deepseek-chat-v3.1 (reference model); reference model: deepseek/deepseek-chat-v3.1)
```

Amounts are USD to 6 decimal places. The number is an estimate
constructed from the run's real per-model token use × live paid
catalog pricing; it is **not** a charge, and the same run's actual
billed cost stays on the preceding Slack line.

## How it works

### 1. Model use for the run

OpenRouter's per-model activity endpoint would be the server-side
source, but `GET /api/v1/activity` requires a **management key** —
with this repo's ordinary inference key it answers `403` ("Only
management keys can fetch activity for an account"), and it is
aggregated by UTC day, so it cannot isolate one run anyway (see
`docs/OPENROUTER_SESSION_COST.MD`).

Instead the runner snapshots OpenCode's own accounting,
`opencode stats --all --json --models`, immediately before the run
starts and again at the terminal exit points (success,
changed-files stop, attempts exhausted — not on a retry), and
diffs the per-model token counts:

```
run use(model) = after(model) - before(model)   (clamped at 0 per field)
```

`--all` makes the totals cumulative/monotonic and the JSON form
carries exact integers per model, each with `steps` (LLM calls),
`input`, `output`, `reasoning`, `cache.read` and `cache.write`
tokens. Retries are inside the snapshot window, so a retried run's
total includes every attempt. In CI the runner starts from an
empty store, so the diff is exactly the run; locally it isolates
the run from whatever else the local store already held. (History
before the run is not taken from OpenRouter per generation ids —
the runner never sees them; the unique billing tag
`docs/OPENROUTER_BILLING_TAG.MD` remains the cross-check in
OpenRouter's own UI analytics.)

### 2. Pricing, pulled from OpenRouter

Pricing comes from the public catalog, fetched live at report
time (no auth, no new secret):

```
GET https://openrouter.ai/api/v1/models
```

Each model's `pricing` object gives USD **per token** (strings,
e.g. `"prompt":"0.00000025"` = $0.25 per million tokens). The base
rates are used; a model's tiered `overrides` (larger-context or
weekend rates) are deliberately ignored, so the estimate prices
every token at the headline rate. One catalog fetch per
end-of-run report.

### 3. Resolving each used model to a paid price

A `:free` model is catalog-priced `$0`, so it must be resolved to
a paid counterpart before it can be priced. In order:

| Used model | Priced as |
|---|---|
| `…:free` whose base slug exists in the catalog (e.g. `liquid/lfm-3-1.7b:free`) | its paid twin, slug with `:free` stripped |
| an already-priced paid model | itself, as-is |
| `openrouter/free`, `-1`-priced router aliases (`openrouter/auto`, …), or a `:free` variant with no catalog twin | the **reference model** |
| anything else not in the catalog | unpriced — listed, excluded from the total |

The reference model defaults to `deepseek/deepseek-chat-v3.1`
(cheap, capable coding model) and is overridden with
`OPENROUTER_HYPOTHETICAL_MODEL=<catalog-slug>`. The Slack line
names the resolution for every non-as-is model, so the estimate is
always auditable — e.g. the `openrouter/free` router has no single
paid twin (OpenRouter picks the underlying free model per
request), which is exactly why a named reference stands in.

### 4. The formula

```
prompt cost     = input                      × prompt price
completion cost = (output + reasoning)       × completion price
cache-read cost = cache.read                 × input_cache_read price
cache-write cost= cache.write                × input_cache_write price
total           = prompt + completion + cache-read + cache-write
```

Notes on the terms:

- **Reasoning is added to output.** OpenCode's stats store them
  disjointly (a step can show `reasoning > output`), while
  OpenRouter bills reasoning tokens as part of completion tokens;
  adding them prices exactly the billed completion volume without
  double-counting.
- **Cache tokens are priced at cache rates**, not the prompt
  rate — cache reads dominate agent workloads (the example above
  is mostly cache-read) and are typically ~10× cheaper. When a
  model lists no cache price in the catalog, cache tokens fall
  back to that model's prompt rate, which overstates rather than
  understates.
- Per-request/per-tool fees (web search, images) are not in the
  catalog's token rates and are not charged by this flow; they
  are outside the estimate.

## Checking it by hand

```bash
# Lifetime totals recorded locally:
cargo run -q --manifest-path rust/script-tools/Cargo.toml \
    --bin script-tools -- openrouter-hypothetical-cost

# Or price one run's delta between two stats snapshots:
./node_modules/.bin/opencode stats --all --json --models > before.json
# ... run something ...
./node_modules/.bin/opencode stats --all --json --models > after.json
cargo run -q --manifest-path rust/script-tools/Cargo.toml \
    --bin script-tools -- openrouter-hypothetical-cost before.json after.json
```

(`openrouter_hypothetical_cost` in `scripts/opencode-common.sh`
wraps the same subcommand.) `OPENROUTER_HYPOTHETICAL_MODEL`
changes the reference model used for `openrouter/free` & friends.

## Assumptions and limitations

- **It is an estimate with named substitutions.** For
  `openrouter/free` runs the underlying model OpenRouter routed to
  is unknown, so the reference model's rates stand in; set
  `OPENROUTER_HYPOTHETICAL_MODEL` to a model you would actually
  pay for to model that alternative. Every substitution is named
  on the Slack line.
- **Pricing is pulled at report time**, i.e. current catalog
  rates, not rates that were live mid-run. Catalog prices change
  rarely, and the line is a what-if, not an invoice.
- **Base rates only.** Tiered `overrides` (past a prompt-size
  threshold, weekends) are ignored; a run on a tiered-priced model
  can be off by that tier's factor for the affected tokens.
- **One local store.** The before/after diff assumes the
  `opencode stats` store only moved because of this run. Two
  OpenCode runs sharing one local store at once would be blended
  into the diff (CI runs are single-tenant, so this is a
  local-development caveat). The actual-cost line has the
  analogous one-key-at-a-time caveat via the key counters.
- **Best-effort reporting.** Missing stats degrade to an
  `unknown (...)` line (or silence when stats are entirely
  unavailable); a failed catalog fetch reports `unknown (could
  not fetch OpenRouter pricing catalog)` — never a guessed $0,
  and never aborts the run.

## References

- Model pricing (`GET /api/v1/models`, `pricing` per token):
  https://openrouter.ai/docs/api/api-reference/models/get-all-models
- Activity endpoint behind the management-key requirement:
  https://openrouter.ai/docs/api/api-reference/analytics/get-user-activity-grouped-by-endpoint
- Related repo docs: `docs/OPENROUTER_SESSION_COST.MD` (actual
  billed cost, reported on the line above this one),
  `docs/COST_ESTIMATE_RESEARCH.MD` (earlier forecasting research;
  its worked example misstates catalog rates as per-1,000-tokens —
  they are per token), `docs/OPENROUTER_BILLING_TAG.MD` (per-flow
  attribution headers).
