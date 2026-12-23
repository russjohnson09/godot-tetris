# AGENTS.md

You are an agent working in this monorepo. This file holds general guidance
for tasks across the codebase.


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
- **`assets/`** – repository assets.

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

## Readability

This repo prioritizes code a human can read top-to-bottom without decoding.
When two versions are both correct, choose the clearer one — not the shorter
or cleverer one. Applies to every language in the repo (Rust, GDScript,
shell, docs-adjacent tooling).

- **Names carry meaning.** Prefer `cells_cleared_this_frame` over `n`; spell
  out abbreviations in public APIs and use domain terms in locals. A reader
  should not have to expand a name mentally.
- **Small, single-purpose functions.** If a function needs a comment to
  explain its control flow, split it or rename it. Keep nesting shallow —
  prefer early returns over deep `if`/`else` pyramids.
- **Explicit over implicit.** Avoid dense one-liners, nested ternaries,
  chained pipelines that hide the data flow, and magic numbers (name them
  constants). The straightforward version is the right version.
- **Comments explain *why*, not *what*.** Don't narrate the code. Reserve
  comments for non-obvious invariants, domain rules, workarounds, and
  surprising behavior; delete comments that just restate the line.
- **Match the file you're in.** Follow the surrounding naming, structure,
  and idioms. Don't introduce a new pattern in one file when the codebase
  already has an established one.
- **Don't be clever for its own sake.** No golfed code, no abbreviations for
  brevity, no "optimization" that obscures intent. Fast enough and readable
  beats fast.
- **Docs track the code.** When you change behavior, update the relevant
  doc comments/docs in the same edit — stale docs are worse than none.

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

## GitHub Actions conventions

Keep workflow files small enough for a human to read top-to-bottom; a
workflow that needs scrolling to understand belongs in pieces.

- **Shared setup lives in composite actions** under `.github/actions/`:
  - `setup-native-deps` — the single apt package list for ubuntu runners
    (Rust build tools, SDL/audio dev libs, Xvfb/GL/ffmpeg, speechd).
    Superset is intentional; add packages there rather than per-workflow.
  - `setup-godot` — pinned Godot editor + export templates
    (`templates: none|linux|android|all`).
  - `build-gdextensions` — generic `cargo build`/`cargo ndk` runner driven
    by a `specs` list.
  - `build-board-games-gdextensions` — same builds with the four
    board_games crates baked in (composite actions cannot `uses:` other
    actions, so it duplicates the small build loop).
- **Sequence multi-leg pipelines with a thin orchestrator + reusable
  workflows**, not one long file and not cross-file `needs:` (which
  doesn't exist). Pattern, see `build-board-games.yml`:
  - The orchestrator has only `jobs.<leg>.uses:
    ./.github/workflows/<leg>.yml` plus `needs:` — failed/skipped needs
    skip dependents automatically.
  - Each leg workflow uses `on: [workflow_call, workflow_dispatch]` so it
    can be dispatched individually from the Actions tab.
  - `./`-relative reusable workflows resolve at the caller's ref, so
    branch pushes test the branch's own copy.
- **Triggers that can't be expressed in one `on:` block** get a tiny
  companion workflow (see `record-assets-on-change.yml`, which calls
  `record-assets.yml` via `workflow_call` when the workflow file itself
  changes on any branch).
- Per-project failures in recording loops are warnings, not job killers
  (`if: always()` on upload steps) — see `record-assets.yml`.

## OpenCode / OpenRouter integration (best practices)

- **Source shared helpers**: `source scripts/opencode-common.sh` before running any task.
- **Build once**: `cargo run -q --manifest-path "$repo_root/rust/script-tools/Cargo.toml" --bin script-tools -- "$@"`; subsequent calls are cheap.
- **Quota monitoring**: run `scripts/opencode-common.sh` → `check_openrouter_quota` and, when using models, `openrouter_hypothetical_cost BEFORE_JSON AFTER_JSON` to estimate out-of-pocket cost.
- **Cost tracking**: snapshot `opencode-stats` before/after a run and report the delta as the run's actual cost (see `docs/OPENROUTER_SESSION_COST.MD`).
- **Notifications**: pipe results through `scripts/send-slack-message` / `send-slack-file` for key usage counters, remaining requests, and free-model exhaustion.
- **Git hygiene**: never rely on git log/commit history to infer requirements; always inspect the current checked-out code.
- **Line endings**: on Linux `\n` is standard; some legacy files still carry `\r\n` — normalize if cross-platform matters.
- *Line endings cleanup*: CRLF (`\r\n`) line endings have been normalized to LF (`\n`) across the repository using `scripts/clean_crlf.py` (Dec 2026).
