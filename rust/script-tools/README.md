# script-tools

Rust replacements for the bulk logic in the bash scripts under
[`scripts/`](../../scripts). The bash scripts remain in place as thin
wrappers that invoke this binary, so existing CI workflows keep working
unchanged.

## Build / run

From the repo root:

```bash
cargo run --manifest-path rust/script-tools/Cargo.toml --bin script-tools -- --help
```

Or build once and call the binary directly:

```bash
cargo build --manifest-path rust/script-tools/Cargo.toml
./rust/script-tools/target/debug/script-tools --help
```

No external crates are used. HTTP is done by shelling out to `curl`
(exactly like the bash scripts), JSON responses are parsed with small
string helpers, and the pure logic is covered by unit tests:

```bash
cargo test --manifest-path rust/script-tools/Cargo.toml
```

## Subcommands

| Subcommand | Replaces |
|---|---|
| `send-slack-message [MESSAGE]` | `scripts/send-slack-message` (message from args or stdin) |
| `send-slack-file [--comment TEXT] [--title TEXT] [--thread-ts TS] FILE...` | `scripts/send-slack-file` |
| `openrouter-remaining` | quota fetch in `check_openrouter_quota` (`opencode-common.sh` keeps the slack messages) |
| `openrouter-key-usage` | current key counters (`remaining`/`usage`/`byok_usage`); `run-opencode-safely` snapshots these around a run and reports the delta as its actual cost — see `docs/OPENROUTER_SESSION_COST.MD` |
| `openrouter-hypothetical-cost [BEFORE_JSON AFTER_JSON]` | what recorded model use would cost out of pocket if free models were not used (stats token use × live OpenRouter catalog pricing, `:free` → paid twin / reference model); `run-opencode-safely` snapshots `opencode stats --all --json` around a run and reports the delta — see `docs/OPENROUTER_HYPOTHETICAL_COST.MD` |
| `print-hours-til-midnight` | `print_hours_til_midnight` in `opencode-common.sh` |
| `run-opencode-safely CONFIG PROMPT ACTION` | `run_opencode_safely` in `opencode-common.sh` |
| `setup-git-config` | `setup_git_config` in `opencode-common.sh` |
| `opencode-stats` | `opencode_stats` in `opencode-common.sh` |

## Environment variables

* `SLACK_BOT_TOKEN`, `SLACK_CHANNEL_ID` — required for slack commands.
* `SLACK_THREAD_FILE` — override the thread-state file path
  (default `${RUNNER_TEMP:-${TMPDIR:-/tmp}}/opencode-slack-<run>-<channel>.thread`).
* `OPENROUTER_API_KEY` — required by `openrouter-remaining` /
  `openrouter-key-usage` (and used best-effort by `run-opencode-safely`).
* `MODEL` — model selection for quota fallback.
* `OPENCODE_BIN` — override the opencode command (default `npx opencode`);
  used by tests to point at a stub.
* `OPENCODE_OPENROUTER_TAG` — unique OpenRouter billing tag for the run;
  set by `scripts/opencode-implement.sh` / `opencode-review.sh`, passed to
  the opencode child process, and echoed in the Slack start message.
  See `docs/OPENROUTER_BILLING_TAG.MD`.
* `OPENCODE_RETRY_SLEEP_SECS` — override the retry backoff start (seconds).
* `OPENROUTER_HYPOTHETICAL_MODEL` — paid reference model priced for
  `openrouter/free` and other models with no paid twin in the
  hypothetical-cost report (default `deepseek/deepseek-chat-v3.1`).
  See `docs/OPENROUTER_HYPOTHETICAL_COST.MD`.
* `OPENROUTER_COST_SETTLE_ATTEMPTS`, `OPENROUTER_COST_SETTLE_SECS` —
  post-run cost polling: at most this many `GET /api/v1/key`
  snapshots (default 3), this many seconds apart (default 5, clamped
  to 0–60), until the usage counters stop moving. Set attempts to 1
  to disable. See `docs/OPENROUTER_SESSION_COST.MD`.

## Tests

`cargo test` runs the unit tests in each module:

- `time` — hours/minutes until UTC midnight for fixed timestamps.
- `file` — supported extensions and file validation.
- `slack` — JSON payload building, `ok`/`error`/`ts` extraction.
- `openrouter` — remaining-quota and key-usage (`usage`/`byok_usage`)
  parsing, and before/after session-cost deltas.
- `hypothetical` — `opencode stats --json` per-model token parsing,
  before/after diffs, OpenRouter catalog pricing parsing, paid-twin/
  reference-model resolution, and hypothetical cost arithmetic.
- `opencode` — retry/backoff decision policy, command resolution,
  OpenRouter billing-tag derivation/sanitization, end-of-run
  quota/cost Slack messages, and cost-settle polling settings.
- `git_helpers` — branch override handling.
