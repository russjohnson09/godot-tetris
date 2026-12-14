# Actual OpenRouter cost of an OpenCode run, reported at end of run

At the end of every `run_opencode_safely` run (implement and review
share it, so both report it), `rust/script-tools` now pulls the
**actual** OpenRouter cost of that run and posts it to the same Slack
thread as the existing quota summary, e.g.:

```
OpenRouter requests left: before 42 after 35 used 7
OpenRouter actual cost this run: $0.125000 credit + $0.250000 BYOK = $0.375000 total (key usage $100.000000 -> $100.125000, byok usage $1.500000 -> $1.750000)
```

Amounts are USD to 6 decimal places. A run on a `:free` model
correctly reports `$0.000000` billed — the quota line above it is the
one that shows how many free requests it consumed, and the
hypothetical-cost line below it
(`docs/OPENROUTER_HYPOTHETICAL_COST.MD`) shows what the run's token
use would have cost at paid rates.

## How it works

No new secret, endpoint permission, or per-request tracking is
needed. The runner already called `GET https://openrouter.ai/api/v1/key`
before and after each run (for the free-request quota); that same
response carries the key's actual billed usage, so `script-tools`
now snapshots the whole thing (`KeySnapshot` in
`rust/script-tools/src/openrouter.rs`):

| Field in `GET /api/v1/key` response | Meaning | Used for |
|---|---|---|
| `data.free_model_daily_requests.remaining` | Free requests left today (resets UTC midnight) | existing quota line |
| `data.usage` | All-time OpenRouter credit spend for this key, USD | **actual billed cost** |
| `data.byok_usage` | All-time estimated inference spend on your own provider keys (BYOK), USD | reported separately |

Before the run a snapshot is taken. At the end of the run — on
*every* terminal exit path (success, changed-files stop, attempts
exhausted; not on a retry) — a second snapshot is taken and:

```
credit cost = after.usage       - before.usage
byok cost   = after.byok_usage  - before.byok_usage   (0 if unreported)
total       = credit cost + byok cost
```

Why the **all-time** `usage` counter rather than `usage_daily`:
`usage_daily` resets at UTC midnight, so a run straddling midnight
would silently under-report (the same wart the quota line has,
where `used` can go negative across a reset). All-time `usage`
never resets, so the delta is the run's cost whenever it started.
`usage_daily`/`usage_weekly`/`usage_monthly` are deliberately not
used for this.

`byok_usage` is kept as its own term because it is OpenRouter's
estimate of what your own provider keys were charged, not an
OpenRouter credit charge; the `total` is just their sum for
comparability with the estimate in `docs/COST_ESTIMATE_RESEARCH.MD`.

### Settling

OpenRouter may lag recording a run's final generations, so the
post-run snapshot is polled (`fetch_settled_snapshot` in
`rust/script-tools/src/opencode.rs`): up to
`OPENROUTER_COST_SETTLE_ATTEMPTS` snapshots (default 3)
`OPENROUTER_COST_SETTLE_SECS` apart (default 5s), stopping as soon
as two consecutive snapshots agree. A quiet run therefore costs one
extra wait of a few seconds; a key with other traffic keeps moving
and the last snapshot wins after the attempts run out. Both
variables are clamped (attempts 1–6, wait 0–60s) and
`OPENROUTER_COST_SETTLE_ATTEMPTS=1` disables polling entirely for
local/stub runs. Reporting is best-effort throughout: no API key or
a failed fetch degrades to the existing `unknown` quota wording and
never aborts the run.

### Checking the counters by hand

```bash
cargo run -q --manifest-path rust/script-tools/Cargo.toml \
    --bin script-tools -- openrouter-key-usage
# remaining=42
# usage=420.006262
# byok_usage=0.000000
```

(or `openrouter_key_usage` from `scripts/opencode-common.sh`, or
`curl -s https://openrouter.ai/api/v1/key -H "Authorization: Bearer $OPENROUTER_API_KEY" | jq .data`.)
Take it before and after a run and subtract — that is exactly what
the runner does.

## Why not the other endpoints?

- **`GET /api/v1/generation?id=<gen-...>`** returns that one
  generation's `total_cost`/`usage` and token counts, and is the
  right tool when you hold the generation ids. OpenCode makes many
  generations internally and the runner never sees their ids, so
  summing them would mean scraping OpenCode's logs for `gen-...`
  strings — fragile, and it would miss anything the logs don't
  print. The key-counter delta needs none of that.
- **`GET /api/v1/activity`** (daily spend/tokens/requests grouped by
  model/endpoint) and **`POST /api/v1/analytics/query`** require a
  **management key**, which this repo's workflows don't have (they
  pass the ordinary inference key), and activity is aggregated by
  UTC day — it cannot isolate one run inside a day. The billing tag
  (`docs/OPENROUTER_BILLING_TAG.MD`) plus the Activity/Apps pages
  remain the cross-check for per-flow breakdowns in the UI.
- **`opencode stats`** (already posted to Slack) is local token/request
  accounting from OpenCode's own store: useful operationally, but it
  is not billed dollars, and it counts whatever is in the local
  store rather than this run alone.
- **Estimating from token counts × catalog prices**
  (`docs/COST_ESTIMATE_RESEARCH.MD`) is a forecast for models you
  are *not* running. For a run that already happened, the key
  counter delta is the actual billed amount, discounts and
  provider routing included. (That same token×price estimate,
  run on the finished run's own stats diff against paid
  counterparts, is what the hypothetical-cost line reports —
  see `docs/OPENROUTER_HYPOTHETICAL_COST.MD`.)

## Assumptions and limitations

- **One run per key at a time.** The delta is everything the key
  spent between the two snapshots. In CI the key is dedicated to
  the run, so the delta is the run's cost; concurrent local runs or
  other tools sharing `OPENROUTER_API_KEY` in the same window are
  included in it. (The per-flow attribution headers still separate
  implement vs review in OpenRouter's own analytics.)
- **A negative delta is reported, not clamped.** All-time usage
  should never decrease; if it somehow does (key rotated mid-run,
  endpoint quirk), the Slack line shows the negative number instead
  of a comforting `$0.000000`.
- **BYOK is an estimate.** See above; the credit term is the actual
  OpenRouter charge.
- **Missing counters degrade honestly.** If a snapshot lacks
  `usage`, the cost line says `unknown` with whichever side is
  known — it never guesses $0. If both snapshots are missing, no
  cost line is posted (same as the quota line today).

No workflow changes were needed: `.github/workflows/opencode-*.yml`
already pass `OPENROUTER_API_KEY` to the scripts, and the reporting
lives in the shared `run_opencode_safely` path those scripts call.

## References

- Key metadata (`GET /api/v1/key`: `usage`, `byok_usage`,
  `free_model_daily_requests`):
  https://openrouter.ai/docs/api_reference/limits
  https://openrouter.ai/docs/api/api-reference/api-keys/get-current-api-key
- Per-generation cost (`GET /api/v1/generation`, `total_cost`):
  https://openrouter.ai/docs/api/api-reference/generations/get-request-&-usage-metadata-for-a-generation.md
- Activity / analytics (management key required):
  https://openrouter.ai/docs/guides/features/activity
  https://openrouter.ai/docs/api/api-reference/analytics/get-user-activity-grouped-by-endpoint
- Management API keys:
  https://openrouter.ai/docs/guides/overview/auth/management-api-keys
- Related repo docs: `docs/OPENROUTER_BILLING_TAG.MD` (per-flow
  attribution), `docs/COST_ESTIMATE_RESEARCH.MD` (forecasting
  non-free cost from token counts × prices).
