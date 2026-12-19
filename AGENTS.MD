# AGENTS.md

You are an agent working in this monorepo. This file holds general guidance
for tasks across the codebase.

## Git hygiene
- Never derive requirements from git log/commits; inspect the current checkout.
- Commit all changes made during the session.
- During automated implements (`opencode-implement`), store a summary of actions taken in `OPENCODE_IMPLEMENT.MD` which should remain untracked in git. This file is included in GitHub artifacts.



## Repository structure

- **Root** (`/home/runner/work/godot-tetris/godot-tetris/`) – top-level documentation, scripts, CI templates, and links to subdirectories.
- **`docs/`** – design documents and reference pages (e.g., SCREENSHOTS.MD, SOLITAIRE.MD, AI_LIBRARIES.MD). Markdown notes for developers and contributors.
- **`scripts/`** – shell helpers for OpenCode automation: `opencode-review.sh`, `check.sh`, `pull-github-job-logs.sh`, and Slack senders (`send-slack-message`, `send-slack-file`). Source `opencode-common.sh` to get shared bulk logic.
- **`build-scripts/`** – Dockerfiles and build tooling for Rust workspaces and Godot projects (screenshots, video capture, Android APK).
- **`godot/`** – Godot 4 projects (e.g., `godot-tetris/`, `godot_othello/`, `godot_openrouter_chat/`). Each is a Godot editor folder containing `.gd` files and a GDExtension built from a matching Rust core crate.
- **`rust/`** – Rust workspace crates. Typical layout per project:
  ```
  rust/<game_name>/
    Cargo.toml
    src/
    app/          # optional ggez GUI / binary entry point
    core/         # game logic / state (rules, events)
    ...
  ```
  Many projects also have a sibling `_godot` extension crate (e.g., `tetris_godot`, `othello_godot`) that implements the Godot plugin over the core.
- **`misc/`**, **`assets/`**, **`hello.md`** – miscellaneous utilities and assets.

### Core vs Front-end pattern
Every game follows a `core` + front‑end split:
- A **display‑independent Rust core** (`core/`) owns rules, state, and event handling.
- A **front‑end** is one of:
  - a **ggez** standalone app (`app/`), e.g., `tetris`, `klondike_app`;
  - a **Godot 4 GDExtension** (`_godot/`), e.g., `tetris_godot`, `othello_godot`;
  - a **terminal/TUI** UI (e.g., `microphone`, `tts_wrapper`).

Run tests/cargo checks from the **repository root**:
```bash
cargo test --manifest-path rust/Cargo.toml -p <crate>
```

## Common workflow steps
1. Locate the relevant crate: `rust/<name>/Cargo.toml`.
2. Read its source and type definitions before editing.
3. Make minimal, idiomatic changes; preserve public signatures and error types unless asked otherwise.
4. Propagate errors with `Result` and `?`; avoid `.unwrap()` or `unsafe` outside tests unless requested.
5. Do not add new dependencies to `Cargo.toml` unless explicitly requested.
6. Verify edits with targeted checks (`cargo check --tests`, `cargo test <test_name>`, and `cargo clippy --all-targets -- -D warnings` for lint cleanliness).
7. Fix root causes of compiler errors; do not silence warnings with `#[allow(...)]`.

### Clippy lints
- The shared ggez workspace (`rust/Cargo.toml`) declares `[workspace.lints]` (`unsafe_code`, `clippy::all`, `unwrap_used`, `expect_used`, `panic`); member crates opt in via `[lints] workspace = true`.
- `rust/clippy.toml` allows unwrap/expect/panic inside `#[test]`/`#[cfg(test)]` code only — non-`#[test]` helpers in `tests/` files are still linted.
- klondike crates override to `deny` per crate. See `docs/technical/CLIPPY_TOML.MD` and `docs/RUST_STYLE_GUIDE.MD` §3.

## Testing Godot projects

House style is dependency-free headless checks: a script that
`extends SceneTree`, run with `godot -s`, exiting 0/1 for CI gating.
Example: `godot/bpm/tests/test_beat_tracker.gd`.

```bash
# One-time per project (registers global class_name scripts):
godot --headless --path godot/<project> --import
# Then run the test script(s):
godot --headless --path godot/<project> -s res://tests/test_<name>.gd
```

Conventions for new tests:
- Put them in `tests/` inside the project; name `test_*.gd`.
- Drive checks through the real scene (`load("res://main.tscn").instantiate()`)
  where practical, and unit-test pure logic classes directly.
- Print `ok -`/`FAIL -` per check and `quit(0)`/`quit(1)` at the end so
  the exit code is meaningful.
- Keep tests headless-safe: no rendering assumptions, no real audio
  device (the Dummy audio driver is fine).
- If a project outgrows this, GUT or gdUnit4 are the standard
  frameworks — but don't add them without being asked.

### GDScript conventions

- Do **not** use `:=` type inference in `.gd` files. It is a parse
  error ("Cannot infer the type of ...") whenever the right-hand side
  is a `Variant` — which is what every GDExtension `#[func]` returns,
  so any call into a Rust extension node breaks the script. Use an
  explicit type (`var count: int = core.tableau_len(pile)`) or a plain
  untyped `var x = ...` (Variant) instead. See
  `godot/board_games/klondike/board.gd` for the pattern.
- Do **not** construct engine objects ad hoc with `TextureRect.new()`,
  `Label.new()`, `ColorRect.new()`, etc. in game code. Put the node in
  a `.tscn` scene and instance it with `preload("res://...").instantiate()`
  instead, so styling, exported properties and child layout live in the
  scene where they can be edited in the inspector. `klondike/card.tscn`
  (one card face) and checkers' `scenes/piece.tscn` are the pattern to
  follow; plain `new()` is only acceptable for trivial one-off helpers
  like invisible click-catcher rects.

## OpenCode / OpenRouter integration (best practices)

- **Source shared helpers**: `source scripts/opencode-common.sh` before running any task.
- **Build once**: `cargo run -q --manifest-path "$repo_root/rust/script-tools/Cargo.toml" --bin script-tools -- "$@"`; subsequent calls are cheap.
- **Quota monitoring**: run `scripts/opencode-common.sh` → `check_openrouter_quota` and, when using models, `openrouter_hypothetical_cost BEFORE_JSON AFTER_JSON` to estimate out-of-pocket cost.
- **Cost tracking**: snapshot `opencode-stats` before/after a run and report the delta as the run's actual cost (see `docs/OPENROUTER_SESSION_COST.MD`).
- **Notifications**: pipe results through `scripts/send-slack-message` / `send-slack-file` for key usage counters, remaining requests, and free-model exhaustion.
- **Git hygiene**: never rely on git log/commit history to infer requirements; always inspect the current checked-out code.
- **Line endings**: on Linux `\n` is standard; some legacy files still carry `\r\n` — normalize if cross-platform matters.

- *Line endings cleanup*: CRLF (`\r\n`) line endings have been normalized to LF (`\n`) across the repository using `scripts/clean_crlf.py` (Dec 2026).
