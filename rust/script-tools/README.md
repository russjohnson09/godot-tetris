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
| `print-hours-til-midnight` | `print_hours_til_midnight` in `opencode-common.sh` |
| `run-opencode-safely CONFIG PROMPT ACTION` | `run_opencode_safely` in `opencode-common.sh` |
| `setup-git-config` | `setup_git_config` in `opencode-common.sh` |
| `opencode-stats` | `opencode_stats` in `opencode-common.sh` |

## Environment variables

* `SLACK_BOT_TOKEN`, `SLACK_CHANNEL_ID` — required for slack commands.
* `SLACK_THREAD_FILE` — override the thread-state file path
  (default `${RUNNER_TEMP:-${TMPDIR:-/tmp}}/opencode-slack-<run>-<channel>.thread`).
* `OPENROUTER_API_KEY` — required by `check-openrouter-quota`.
* `MODEL`, `SECONDARY_MODEL` — model selection for quota fallback.
* `OPENCODE_BIN` — override the opencode command (default `npx opencode`);
  used by tests to point at a stub.
* `OPENCODE_OPENROUTER_TAG` — unique OpenRouter billing tag for the run;
  set by `scripts/opencode-implement.sh` / `opencode-review.sh`, passed to
  the opencode child process, and echoed in the Slack start message.
  See `docs/OPENROUTER_BILLING_TAG.MD`.
* `OPENCODE_RETRY_SLEEP_SECS` — override the retry backoff start (seconds).

## Tests

`cargo test` runs the unit tests in each module:

- `time` — hours/minutes until UTC midnight for fixed timestamps.
- `file` — supported extensions and file validation.
- `slack` — JSON payload building, `ok`/`error`/`ts` extraction.
- `openrouter` — remaining-quota parsing and status messages.
- `opencode` — retry/backoff decision policy, command resolution, and
  OpenRouter billing-tag derivation/sanitization.
- `git_helpers` — branch override handling.
