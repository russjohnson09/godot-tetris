# OpenCode implement pipeline notes

Records findings from reviewing the `opencode-implement` workflow chain
(BOT_TASKS.MD item 4) so the step is reliable enough to read unchecked
tasks from `BOT_TASKS.MD` and complete them via OpenCode.

## Chain

Workflow step "Run OpenCode implement"
→ `scripts/opencode-implement.sh`
→ `scripts/opencode-common.sh` (`run_script_tools run-opencode-safely ...`)
→ `rust/script-tools` (`run_oponce-safely` / `RunConfig`)
→ `opencode run` with `OPENCODE_CONFIG=opencode-configs/implement.json`.

## Findings and fixes

### Fixed: workflow `if` condition semantics

Old:

```yaml
if: github.event_name != 'push' || startsWith(github.event.head_commit.message, 'action:')
```

Because the workflow only triggers on `push`, this effectively ran only when the head commit message starts with `action:` — matching task 3 ("stop if the commit doesn't start with 'action:'"). But the `!= 'push' ||` part made any non-push event run unconditionally, which is confusing if additional triggers are ever added.

New:

```yaml
if: github.event_name == 'push' && startsWith(github.event.head_commit.message, 'action:')
```

Behavior on `push` is unchanged (skipped/not failed when the commit doesn't start with `action:`), and non-push events no longer run unintentionally.

### Fixed: `check_openrouter_quota` aborted the run when the OpenRouter key was missing

Old `opencode-common.sh` did `remaining=$(run_script_tools openrouter-remaining)` under `set -euo pipefail`. With `OPENROUTER_API_KEY` unset, `openrouter-remaining` fails (missing env var), the command substitution fails, and the whole implement script aborts. That contradicted the documented best-effort intent ("quota tracking never aborts the opencode run", `rust/script-tools/src/opencode.rs::fetch_remaining`).

New behavior: the check is best-effort; when the key is unavailable it sends a Slack note and returns successfully so the run continues.

```bash
if ! remaining=$(run_script_tools openrouter-remaining 2>/dev/null); then
    send_slack_message "OpenRouter quota check skipped (key not configured)"
    return 0
fi
```

### Verified already correct

- `cargo check --manifest-path rust/script-tools/Cargo.toml` passes (Rust tooling compiles).
- Concurrency: one run per branch per workflow (`cancel-in-progress: false`, queued runs wait).
- Task 2: explicit `cp` of individual template files instead of globs (see workflow's Godot template step).
- Task 3: step is skipped (not failed) when the head commit message doesn't start with `action:`.
- The step calls `scripts/opencode-implement.sh`, which calls the Rust `script-tools` runner that invokes `opencode` with `opencode-configs/implement.json` via `OPENCODE_CONFIG`.
