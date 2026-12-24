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

The only external crates are `lewton` (pure-Rust Ogg Vorbis decode)
and `hound` (WAV write) for `ogg-to-wav`; everything else is
std-only. HTTP is done by shelling out to `curl` (exactly like the
bash scripts), JSON responses are parsed with small string helpers,
and the pure logic is covered by unit tests:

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
| `ogg-to-wav [--output OUT.wav] [--trim-silence] FILE.ogg...` | `scripts/ogg-to-wav` — decodes each Ogg Vorbis file to a 16-bit PCM WAV next to it (`FILE.wav`), or to `--output` when one file is given; replaces `ffmpeg -i in.ogg -acodec pcm_s16le out.wav` for Godot SFX assets (see `docs/technical/GODOT_AUDIO_OGG_VS_WAV.MD`). `--trim-silence` removes leading/trailing silence (defaults: -35 dBFS threshold, 20 ms pre-roll, 100 ms tail; override with `--trim-threshold-db`, `--trim-preroll-ms`, `--trim-tail-ms`) so one-shot SFX start on the transient — used for `godot/board_games` card-place sounds |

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
  set by `scripts/opencode-review.sh`, passed to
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

## Slack token scopes (`send-slack-file` vs `send-slack-message`)

The two Slack senders need different bot scopes on the Slack app
that issued `SLACK_BOT_TOKEN`:

| Command              | Required bot scope(s) | Slack API methods |
|----------------------|-----------------------|-------------------|
| `send-slack-message` | `chat:write`          | `chat.postMessage` |
| `send-slack-file`    | `files:write` (plus `chat:write` for the companion messages) | `files.getUploadURLExternal`, `files.completeUploadExternal` |

Both file methods list `files:write` as their required bot scope in
the [Slack API docs](https://api.slack.com/methods/files.getUploadURLExternal)
and
[docs](https://api.slack.com/methods/files.completeUploadExternal).
There is no upload endpoint usable with `chat:write` alone.

If the token only has `chat:write`, `./scripts/send-slack-file`
fails at the first upload call with Slack's
`{"ok":false,"error":"missing_scope","needed":"files:write","provided":"chat:write"}`
response. The script now surfaces that as an actionable error
naming the missing scope. To fix the token itself:

1. Open the app at <https://api.slack.com/apps>, go to
   **OAuth & Permissions → Bot Token Scopes**, and add `files:write`
   (keep `chat:write`).
2. **Reinstall the app** to the workspace so the new scope is granted.
3. Update `SLACK_BOT_TOKEN` (environment / CI secret) with the
   reinstalled bot token, then re-run e.g.
   `./scripts/send-slack-file hello.txt`.

Verified live with a token carrying both `files:write` and
`chat:write`: `./scripts/send-slack-file hello.txt` succeeds end
to end (`files.getUploadURLExternal` returns `ok:true`, the
raw-bytes POST to `upload_url` returns HTTP 200, and
`files.completeUploadExternal` returns `ok:true`), including the
`--comment` and `--title` variants. No code change was needed
once the token gained `files:write`; the `missing_scope` handling
above remains for tokens that lack it.

File types accepted locally are images, videos, zips and plain
text (`.txt`); Slack additionally enforces its own
`file_type_not_allowed` / `blocked_file_type` rules server-side.
The upload bytes are POSTed to the pre-signed `upload_url` as raw
bytes (`curl --data-binary @FILE`), which the
`files.getUploadURLExternal` docs list alongside multipart form
encoding.

## Tests

`cargo test` runs the unit tests in each module:

- `time` — hours/minutes until UTC midnight for fixed timestamps.
- `file` — supported extensions and file validation.
- `slack` — JSON payload building, `ok`/`error`/`ts` extraction,
  actionable `missing_scope` errors, escaped-slash `upload_url` parsing.
- `openrouter` — remaining-quota and key-usage (`usage`/`byok_usage`)
  parsing, and before/after session-cost deltas.
- `hypothetical` — `opencode stats --json` per-model token parsing,
  before/after diffs, OpenRouter catalog pricing parsing, paid-twin/
  reference-model resolution, and hypothetical cost arithmetic.
- `opencode` — retry/backoff decision policy, command resolution,
  OpenRouter billing-tag derivation/sanitization, end-of-run
  quota/cost Slack messages, and cost-settle polling settings.
- `git_helpers` — branch override handling.
- `audio` — OggS header sniffing, last-page granule-position parsing,
  and a real decode of `tests/fixtures/tone.ogg` (a generated 0.1 s
  sine, encoded with `ffmpeg -c:a libvorbis`) verified through
  `hound::WavReader`.
