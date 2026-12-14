# OpenRouter billing tag for OpenCode runs

Every automated OpenCode run in this repo (implement and review) sends a
unique tag on its OpenRouter requests, so spend from the different flows
can be told apart in OpenRouter's billing/analytics even though they all
share one `OPENROUTER_API_KEY`.

## How it works

OpenRouter's documented mechanism for this is *app attribution*: the
`HTTP-Referer` and `X-OpenRouter-Title` headers on each request. The
referer URL is the app identifier; the title is its display name in
analytics and per-generation logs. There is no separate generic
"tags" header.

Each flow here declares its own headers under
`providers.openrouter.headers` in its OpenCode config (V2 config
shape):

| Flow     | Config                        | `HTTP-Referer`                                       | `X-OpenRouter-Title`           |
|----------|-------------------------------|------------------------------------------------------|--------------------------------|
| implement| `opencode-configs/implement.json` | `https://godot-tetris-opencode-implement.example.com` | `godot-tetris opencode implement` |
| review   | `opencode-configs/review.json`    | `https://godot-tetris-opencode-review.example.com`    | `godot-tetris opencode review`    |

Notes:

- The referer host differs per flow on purpose: OpenRouter identifies
  an app by the referer *origin*, so distinct paths on one host would
  collapse into a single app. The `.example.com` hosts are never
  resolved; the referer is only an identifier string (the same pattern
  as OpenRouter's own `https://internal-service.example.com` example
  for internal services).
- `X-OpenRouter-App-Visibility: hidden` keeps these internal
  automation apps out of OpenRouter's public rankings/marketplace
  while attribution (and your own analytics) keeps working. Per
  OpenRouter's docs this is decided when the app is first created;
  it cannot be changed by later requests.
- The headers only apply to the `openrouter` provider. The
  quota-fallback secondary model (`google/...`) is unaffected.

In addition, `scripts/opencode-implement.sh` and
`scripts/opencode-review.sh` export `OPENCODE_OPENROUTER_TAG`
(`godot-tetris-opencode-implement` / `...-review`).
`rust/script-tools` derives the same tag when the variable is unset,
passes it to the opencode child process as an env var, and includes
it in the Slack "run started" message, so a run's tag is visible in
the run log without opening OpenRouter.

## Seeing the breakdown

- Per-app analytics for a flow:
  `https://openrouter.ai/apps?url=<that flow's HTTP-Referer>`
  (model usage over time, token consumption).
- The Logs page shows the app title per generation.
- The Activity page/export groups by model, API key, and creator —
  the tag separates flows that share all three by giving each flow
  its own attributed app.

## Actual cost at the end of a run

The tag above separates flows in OpenRouter's own UI. For the
per-run dollar figure in Slack, `run_opencode_safely` also snapshots
the key's all-time `usage` counter (`GET /api/v1/key`) before and
after the run and posts the delta as the run's actual cost on every
terminal exit path. See `docs/OPENROUTER_SESSION_COST.MD`.

## Adding a new tagged flow

1. Give it its own config file under `opencode-configs/` with a
   distinct referer host and title under
   `providers.openrouter.headers`.
2. Export a matching `OPENCODE_OPENROUTER_TAG` from its runner
   script (keep the two strings in sync by hand; the script-tools
   unit tests cover tag derivation/sanitization, not the JSON).

## References

- OpenRouter app attribution (headers, hidden visibility):
  https://openrouter.ai/docs/app-attribution
- OpenRouter API headers (`HTTP-Referer`, `X-OpenRouter-Title`):
  https://openrouter.ai/docs/api_reference/overview#headers
- OpenCode providers (`providers.<id>.headers`):
  https://opencode.ai/docs/providers#requests
