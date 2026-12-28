# AGENTS.md

You are an agent working in this monorepo. This file holds general guidance
for tasks across the codebase.


## Repository structure

- **Root** – top-level documentation, scripts, CI templates, and links to subdirectories.
- **`docs/`** – design documents and reference pages (e.g., SCREENSHOTS.MD, SOLITAIRE.MD, RUST_STYLE_GUIDE.MD). Markdown notes for developers and contributors.
- **`scripts/`** – shell helpers for OpenCode automation: `opencode-review.sh`, `check.sh`, `pull-github-job-logs.sh`, and Slack senders (`send-slack-message`, `send-slack-file`). Source `opencode-common.sh` to get shared bulk logic.
- **`build-scripts/`** – Dockerfiles and build tooling for Rust workspaces and Godot projects (screenshots, video capture, Android APK).
- **`godot/`** – Godot 3.6 (GLES2) projects: `board_games_godot3` (the six-game collection), the per-game `*_godot3` GDNative extension crates (each a `rust/` workspace inside the project), and `os_info_godot3` (pure GDScript). The Godot 4 projects were removed after the migration to Godot 3 finished; the rationale for 3 vs 4 lives in `docs/technical/deploy_targets/raspberry_pi/`.
- **`rust/`** – Rust workspace crates. Every project is its own
  workspace rooted at `rust/<game_name>/Cargo.toml` (the old shared
  `rust/Cargo.toml` ggez workspace has been fully split). Typical
  layout per project:
  ```
  rust/<game_name>/
    Cargo.toml          # [workspace] root for core/ + app/
    src/
    app/          # optional ggez GUI / binary entry point
    core/         # game logic / state (rules, events)
    ...
  ```
  The board games additionally have a Godot 3 GDNative front-end
  crate each, living under `godot/<name>_godot3/rust/` (see the
  GDNative section below).
- **`assets/`** – repository assets.

### Core vs Front-end pattern
Every game follows a `core` + front‑end split:
- A **display‑independent Rust core** (`core/`) owns rules, state, and event handling.
- A **front‑end** is one of:
  - a **ggez** standalone app (`app/`), e.g., `tetris`, `klondike_app`;
  - a **Godot 3 GDNative** node (`godot/<name>_godot3/rust`), e.g., `klondike_godot3`;
  - a **terminal/TUI** UI (e.g., `microphone`, `tts_wrapper`).

Run tests/cargo checks from the **repository root**, using the
workspace root manifest for the crate's project (e.g.
`rust/tetris/Cargo.toml`, `rust/klondike/Cargo.toml`):
```bash
cargo test --manifest-path rust/<project>/Cargo.toml --workspace
# or for a single crate:
cargo test --manifest-path rust/<project>/Cargo.toml -p <crate>
```

## Quality attributes for new code

When designing, reviewing, or adding features, name the quality
attributes that matter (maintainability, testability, determinism,
debuggability, etc.) and write checkable acceptance criteria for them.
Put rules/logic in the display-independent `core/` crates, keep logic
deterministic (seeded RNG, no wall-clock/global state), and attach a
test or explicit manual check to each criterion. See
`docs/technical/quality/QUALITY_ATTRIBUTES.MD` for guidance based on the
arc42 quality model (quality characteristics, requirements format, and
solution approaches), and
`docs/technical/quality/AI_GENERATED_CODE.MD` for how these qualities
apply to AI-generated code.

## Common workflow steps
1. Locate the relevant crate: `rust/<name>/Cargo.toml`.
2. Read its source and type definitions before editing.
3. Make minimal, idiomatic changes; preserve public signatures and error types unless asked otherwise.
4. Propagate errors with `Result` and `?`; avoid `.unwrap()` or `unsafe` outside tests unless requested.
5. Do not add new dependencies to `Cargo.toml` unless explicitly requested.
6. Verify edits with targeted checks (`cargo check --tests`, `cargo test <test_name>`, and `cargo clippy --all-targets -- -D warnings` for lint cleanliness).
7. Fix root causes of compiler errors; do not silence warnings with `#[allow(...)]`.

### Rust `target/` disk usage

`rust/` holds ~40 independent Cargo workspaces (every project has its
own workspace root), each with its own `target/` — together they can
exceed 100 GB. When disk gets tight, reclaim it with:

```bash
./build-scripts/cargo-clean-all.sh --dry-run   # preview sizes
./build-scripts/cargo-clean-all.sh             # cargo clean per workspace root
```

See `docs/REDUCE_DUPLICATE_DEPS.MD` for why the workspaces are split
and whether the duplicated `target/` directories can be reduced.

### Clippy lints
- Each workspace root declares `[workspace.lints]` (`unsafe_code`, `clippy::all`, `unwrap_used`, `expect_used`, `panic`); member crates opt in via `[lints] workspace = true`.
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

## Rebuilding Godot extensions

Every Godot project in this repo is Godot 3.6 with GDNative. The
`*.gdnlib` files load the cdylib out of the project's `bin/` dir
(e.g. `godot/board_games_godot3/bin/libklondike_godot3.so`), staged
there from the per-crate `target/` output — so `cargo
check`/`clippy`/`test` do **not** update what the editor runs.
After any change that can affect a GDNative crate — the
`*_godot3` crate itself *or* a dependency it links (e.g.
`checkers_core`, `klondike_core`) — finish by rebuilding and
restaging:

```bash
(cd godot/board_games_godot3 && ./build.sh)   # all seven crates
# or one crate:
(cd godot/<name>_godot3/rust && cargo build) && \
  cp godot/<name>_godot3/rust/target/debug/lib<name>_godot3.so \
     godot/board_games_godot3/bin/
```

Build with `--no-default-features` (or `NO_DEFAULT_FEATURES=1` for
the build.sh scripts) when no Godot 3 binary is on PATH — it builds
against the vendored `gdnative_api.json` instead of regenerating it
from `GODOT3`. Do this every time, not just when asked.

**Assume extensions are already built.** When testing or editing
`godot/board_games_godot3` (and the other `godot/` projects), treat
every GDNative `.so`/`.dll` under `bin/` as present. Not every
environment pre-builds them — so if the `bin/` library you need is
missing, build it with the commands above before running the smoke
tests or the editor. Either way, you may reference extension classes
directly in GDScript (`NativeScript` resources bound through the
`*.gdnlib`s); don't add fallback paths for a missing extension.

## Godot 3 GDNative projects (`godot/*_godot3/`)

All Godot work in this repo is Godot 3 (GDNative, GLES2 — chosen for
the Raspberry Pi 3B; see
`docs/technical/deploy_targets/raspberry_pi/` for the 3-vs-4
rationale). The per-game extension crates live under
`godot/<name>_godot3/`: `tripeaks_godot3` (the original PoC),
`klondike_godot3`, `spider_godot3`, `golf_godot3`, `chess_godot3`,
`checkers_godot3`, `firebase_auth_godot3`. Each is a minimal Godot 3
project: a `rust/` crate (`gdnative = "0.11.3"`, own workspace +
`[patch.crates-io]` to `rust/vendor/`), a `*.gdnlib`, a
`project.godot`, and asset-free `tests/smoke.{gd,tscn}`.

- `rust/vendor/` holds patched `gdnative-core`/`gdnative-sys`
  copies — see `rust/vendor/README.md` for the three patches
  (null-args fix, bindgen opaque-struct workaround,
  `native_call_cb` allowlist). Every `*_godot3` crate must patch
  to these, not to crates.io.
- `build.sh` runs `cargo build` and copies the `.so` into `bin/`.
  The default `custom-godot` feature regenerates the GDNative API
  JSON at build time and needs `GODOT_BIN` (or `GODOT3`) pointing
  at a Godot 3.x binary; `cargo build --no-default-features`
  builds against the vendored `gdnative_api.json` instead (what
  `rust-checks.yml` uses — no Godot 3 binary in CI).
- The `.gdnlib` needs `Server.64=` in addition to `X11.64=` — the
  Linux headless binary reports platform "Server".
- Smoke tests are `NativeScript` sub-resource scenes with no
  imported assets; run them directly on a headless Godot 3.6
  binary: `godot3 --path godot/<name>_godot3 tests/smoke.tscn`.
- API deltas vs. the Godot 4 `#[godot_api]` sources: constants are
  exposed as methods (gdnative has no constants), signals via
  `register_with`/`ClassBuilder::signal`, `#[method]` args are
  Rust primitives (`String`, `i64`, `bool`), returns use
  `Dictionary`/`Variant`, and virtuals are `_ready`/`_process`
  with `#[base] owner: &Node`.

## Godot 3 board games project (`godot/board_games_godot3/`)

`godot/board_games_godot3/` is the Godot 3 (GLES2) board-games
project: six games (Klondike, Spider, Golf, TriPeaks, Chess,
Checkers) plus the game-select menu, shared `scenes/`, Firebase
sign-in, and the version watermark, all on Godot 3.6 wired to the
`*_godot3` GDNative libraries. (It was ported from a Godot 4
project of the same games, removed after the migration; the port
notes below are kept for reference.)

- **Extension wiring**: each game scene references its core via a
  `*.gdnlib` + `NativeScript` sub-resource; the DLLs/.so live in
  `bin/` (`./build.sh` copies them from the per-game
  `godot/*_godot3/rust` workspaces).
- **Fonts**: Godot 3 has no `font_size` theme item — sizes live in
  `DynamicFont` resources under `fonts/` (`lato_regular_*`,
  `lato_bold_*`, `imfell_*` per size), referenced by the theme and
  scene `custom_fonts/font` overrides. Scripts build a
  `DynamicFont` at runtime for touch-scaled text.
- **Assets**: `.import` sidecars are **not** committed (like
  `godot/launcher_godot3/`) — the Godot 3 editor regenerates them
  (e.g. `svg/scale=1.0` for board cards) plus the `.stex`/`.sample`/
  `.fontdata` binaries on first open (`./import.sh`, or CI's
  `--editor --quit` under xvfb). `.import/` and `*.import` are
  gitignored.
- **Verification**: `./test.sh` runs `tests/smoke_all.gd` headless —
  instantiates every game scene and drives its GDNative core
  (`new_game` + seed + stock queries). All six games pass.
- **Godot 4 -> 3 API notes** (from the port): `signal foo(x: T)` ->
  `signal foo(x)`; `String(x)` -> `str(x)` (String() fails on
  null); `seed` is reserved (global function) so locals/params must
  avoid it; `export_range(...)` is Godot 4-only (use
  `export(float, min, max, step)`); typed arrays `Array[T]` are
  Godot 4-only; `Engine.is_editor_hint()` -> `Engine.editor_hint`;
  `get_tree().change_scene_to_file()` -> `change_scene_to(load(...))`;
  `Vector4`/`Vector2i` don't exist; `Time` -> `OS`;
  `queue_redraw()` -> `update()`; `is_empty()` -> `empty()`;
  `Color.WHITE` -> `Color.white`; `MOUSE_BUTTON_*` -> `BUTTON_*`;
  `PackedScene.instance()` not `instantiate()`; `VisualServer` not
  `RenderingServer`; `Directory`/`File` not `DirAccess`/`FileAccess`;
  LineEdit signal is `text_entered`; SceneTree yields use
  `idle_frame`.

## OS info display project (`godot/os_info_godot3/`)

`godot/os_info_godot3/` is a pure-GDScript (no GDNative, no Rust)
Godot 3.6 GLES2 project that displays the current OS details on
screen: distro (via `/etc/os-release` `PRETTY_NAME`), kernel/arch
(`uname -srm`), hostname, engine version, renderer driver, GPU name
(`VisualServer.get_video_adapter_name()`), CPU model
(`/proc/cpuinfo`), core count, screen size/DPI/refresh rate, locale,
user-data dir, time zone, and a live clock line refreshed every second.

- Headless check: `./test.sh` runs `tests/smoke.tscn`; it uses
  `xvfb-run` automatically when `DISPLAY` is unset (the Pi often has
  no X display, and Godot 3.6 has no `--headless` flag).
- Platform notes learned while writing it: `OS.get_processor_name()`
  logs an engine error and returns `""` on X11 machines whose
  `/proc/cpuinfo` lacks a `model name` line (e.g. ARM), so the project
  parses the file directly on X11; `OS.get_screen_refresh_rate()` can
  be `nan` under xvfb (guard with `is_nan()`); `String.join` needs a
  `PoolStringArray` in Godot 3.

## Testing Godot projects

Godot 3 has no `--headless` or `--import` flag: headless runs use
`xvfb-run`, and the `--editor --quit` scan is what regenerates the
`.import/` sidecars (`godot/board_games_godot3/import.sh` wraps it).
House style is dependency-free checks: a script that `extends
SceneTree`, run with `godot3 -s`, exiting 0/1 for CI gating — or a
smoke `NativeScript` scene run directly as the main scene.
Examples: `godot/os_info_godot3/test.sh`, the per-game
`godot/*_godot3/tests/smoke.{gd,tscn}`, and
`godot/board_games_godot3/test.sh` (`tests/smoke_all.gd` +
`tests/test_game_select_input.gd`).

```bash
# One-time per project (regenerates .import/ sidecars):
xvfb-run -a godot3 --editor --quit --path godot/<project>
# Then run the test script(s):
xvfb-run -a godot3 --path godot/<project> -s res://tests/test_<name>.gd --audio-driver Dummy
```

Conventions for new tests:
- Put them in `tests/` inside the project; name `test_*.gd`.
- Drive checks through the real scene (`load("res://main.tscn").instance()`)
  where practical, and unit-test pure logic classes directly.
- Print `ok -`/`FAIL -` per check and `quit(0)`/`quit(1)` at the end so
  the exit code is meaningful.
- Keep tests headless-safe: no rendering assumptions, no real audio
  device (the Dummy audio driver is fine), and guard calls that can
  return `nan` under xvfb (`OS.get_screen_refresh_rate()`).
- If a project outgrows this, GUT 9 (the Godot 3-compatible line) is
  the standard framework — but don't add it without being asked.

### GDScript conventions

- Do **not** use `:=` type inference in `.gd` files. It is a parse
  error ("Cannot infer the type of ...") whenever the right-hand side
  is a `Variant` — which is what every GDNative `#[method]` returns,
  so any call into a Rust extension node breaks the script. Use an
  explicit type (`var count: int = core.tableau_len(pile)`) or a plain
  untyped `var x = ...` (Variant) instead. See
  `godot/board_games_godot3/klondike/board.gd` for the pattern.
- Do **not** construct engine objects ad hoc with `TextureRect.new()`,
  `Label.new()`, `ColorRect.new()`, etc. in game code. Put the node in
  a `.tscn` scene and instance it with `preload("res://...").instance()`
  instead, so styling, exported properties and child layout live in the
  scene where they can be edited in the inspector. `klondike/card.tscn`
  (one card face) and checkers' `scenes/piece.tscn` are the pattern to
  follow; plain `new()` is only acceptable for trivial one-off helpers
  like invisible click-catcher rects.
- **Custom-drawn boards/canvases must be `tool`.** Any `.gd` that
  renders via `_draw()` (boards, card tables, piece layers) gets
  `tool` on line 1 so the scene previews in the editor instead of
  showing an empty rect. The script must then handle "no bound core"
  (`Engine.editor_hint` / `core == null`): draw a static preview
  position from hardcoded data — never call into a GDNative node
  that isn't there — and keep all input inert in the editor. See
  `godot/board_games_godot3/klondike/` (whole project) and
  `godot/board_games_godot3/chess/board_view.gd` for the pattern.
- **All interactive UI must respect the mobile safe area.** On
  Android (and iOS) the display has unsafe regions — camera cutouts
  (notches), gesture navigation bars, rounded corners — and any UI
  placed there is obscured or untappable. Every `board_games_godot3`
  screen (game boards, menus, dialogs, HUD labels) must inset its
  content by `OS.get_window_safe_area()` when running on Android/iOS,
  and recompute the insets on resize/orientation change. Convert the
  safe rect from screen pixels into canvas units through the
  viewport's final transform before applying it as offsets/margins.
  `godot/board_games_godot3/klondike/board.gd` (`_apply_safe_area` /
  `_safe_area_insets`, wired to the root's `resized` signal) is the
  reference implementation — copy that pattern when adding or
  modifying any screen. When reviewing or writing UI code, treat
  "nothing interactive sits in an unsafe region" as an acceptance
  criterion, not an afterthought.
- **Rust enums exposed to GDScript are integer-returning methods.**
  gdnative has no constants or enums, so the `*_godot3` crates expose
  enum variants as `#[method]`s returning `i64` (e.g.
  `core.game_mode_ai()`). Call those at GDScript call sites — do
  **not** pass raw magic ints, and do **not** mirror the values as
  GDScript-side constants.

## Asset provenance docs (required)

Third-party and generated assets are documented under `docs/assets/`
and per-project asset folders. **Any change that adds, removes,
replaces, or modifies an asset file (images, audio, fonts, tilesets,
models) MUST update the relevant docs in the same change** — an asset
change without its doc update is incomplete work.

The system has three layers; keep all applicable ones current:

1. **`docs/assets/used/<PACK>_<AUTHOR>.MD`** — one provenance doc per
   adopted pack or standalone asset. Records author, source URLs,
   license, what was adopted vs. rejected, any modifications made to
   the files, and the license checklist (see existing files like
   `MEGABOT_ANSIMUZ.MD` for the format).
2. **Per-project manifest** — `assets/ASSETS_USED.md` (or
   `SOURCES.MD`/a folder `README.md` for audio) inside the consuming
   project, listing each file and the script/code that uses it (see
   `godot/board_games_godot3/assets/cards/README.md`,
   `rust/klondike/docs/ASSETS_USED.MD`).
3. **`docs/FREE_SOUNDS_AND_IMAGES.MD`** — the repo-wide index; add a
   section per asset source with a file/source/license table.

`docs/assets/researched/` holds candidate-asset notes from before a
pack was chosen — add entries there when researching options, and
move/link to `used/` once adopted. `docs/assets/DONATION_LINKS.MD`
tracks author donation pages for adopted packs.

Rules of thumb:

- Never adopt an asset whose license is unknown or non-commercial;
  CC0/public domain is the default bar (see the checklist in
  `docs/FREE_SOUNDS_AND_IMAGES.MD`).
- Record modifications (recolors, crops, resizes, composites) in the
  provenance doc — modified files are still covered by the pack
  license but the doc must say what changed.
- Generated/procedural assets are noted as generated, not external,
  in the manifest.

## GitHub Actions

When editing `.github/workflows/` or `.github/actions/`, read
`docs/GITHUB_ACTIONS.MD` first — it documents the composite-action and
orchestrator/reusable-workflow conventions this repo follows.

## Branching

This repo follows a simplified git flow (see `docs/technical/GIT_FLOW.MD`):
`main` is the release branch, `dev` is the integration branch. Branch new
work from `dev` and open PRs **into `dev`**; `main` only moves via
`dev → main` release PRs. `main` is protected by rulesets in
`github/rulesets/` requiring the `Rust tests and clippy` check.
`dev` retains deletion/non-fast-forward
protection, but its PR/status-check ruleset is disabled so release-merge
conflict resolutions can be pushed directly when needed.

## Repository rulesets

Branch rulesets for `main` and `dev` are tracked as code in
`github/rulesets/*.json`
(one file per ruleset, full API payload). After editing them, apply with:

```bash
./scripts/apply-rulesets.sh          # sync to GitHub (matched by name)
./scripts/apply-rulesets.sh --dry-run
```

Merging a ruleset JSON change does **not** activate it — the script must
be run manually with an admin-authenticated `gh` CLI. The required status
check contexts in `github/rulesets/main-2.json` must match the job `name:`
values in `.github/workflows/rust-checks.yml`; renaming a job without
updating the ruleset will block merges.

## Commits

Commits made by Devin must use a per-commit identity so they are
distinguishable from the human maintainer's commits. Do **not** set
`user.name`/`user.email` in git config (global or local). Instead pass
the identity on the commit command itself:

```bash
git -c user.name="Devin" -c user.email="devin@cognition.ai" commit ...
```

Keep the `Co-Authored-By: Devin` trailer in the commit message as an
additional marker.

The unattended background task (`devin-implement-issue.yml`, called by
`devin-implement-issue-on-open.yml` when an issue is opened, or by
`devin-issue-comment.yml` for `/devin` comment commands) uses a different identity: the
**russjohnson-devin-bot GitHub App**. It mints an installation token via
`actions/create-github-app-token` (secrets `DEVIN_APP_CLIENT_ID` +
`DEVIN_APP_PRIVATE_KEY`) and that token drives checkout/push, `gh pr
create`, issue comments, and commits — so PRs, comments, and commits
all appear as `russjohnson-devin-bot[bot]`. Commit author email is built at runtime
as `<bot-user-id>+russjohnson-devin-bot[bot]@users.noreply.github.com`
(the id comes from `gh api /users/<slug>[bot]`, *not* the app id).
Installation tokens expire after 1 hour, so steps that run `gh`/`git`
after a long `devin` pass re-mint via `scripts/mint-github-app-token.sh`
(see `docs/GITHUB_ACTIONS.MD`).
GitHub App bots cannot be issue assignees, so the on-open pick-issue job
claims work with a `devin-claimed` label + bot comment instead of
`--add-assignee`. The picker only takes fully unlabeled, unassigned
issues: any label makes an issue ineligible.

Issues labelled `wiki` route to the wiki updater instead:
`devin-wiki-on-label.yml` (on `issues` opened/labeled, plus
workflow_dispatch) claims them with the same `devin-claimed` convention
and calls `devin-wiki.yml`, which clones the `<repo>.wiki.git` repo into
`wiki/`, runs a devin pass restricted to wiki pages, and pushes the
result straight to the wiki `master` branch — wikis have no PR flow.

Issue comments are driven by explicit commands (`devin-issue-comment.yml`):
`/devin ask <question>` gets a reply-only run (devin drafts `ANSWER.md`,
the workflow posts it as a comment), and `/devin ...` (or
`/devin implement ...`) triggers an implementation run that reads the
comment thread and pushes to the issue's existing `devin/issue-N-*`
branch/PR. PR conversations are ignored.

Requested PR changes are handled by `devin-pr-review-changes.yml`: a
blocking (`changes_requested`) review on a `devin/issue-N-*` PR routes
the review body and inline comments back into
`devin-implement-issue.yml` as extra instructions, so devin pushes the
fixes to the same branch/PR instead of opening a new one. Responses
stop after 3 blocking reviews (otherwise the reviewer app below and
the implementer can loop forever), and fork or non-devin PRs are
ignored.

Once the PR's checks go green the same check-wait step squash-merges
the PR into `dev` — updating the branch from `dev` first when the
strict-status-check ruleset rejects the merge, and arming auto-merge
if a human gate is the blocker instead. Merging only runs when the
repository variable `ALLOW_DEVIN_AUTOMERGE` is `true`; otherwise the
green PR is left open for manual merge. `dev`'s ruleset requires no
approving review, so merge-on-green ignores the reviewer app's
verdict — an outstanding `CHANGES_REQUESTED` does not hold the merge.

PR review is a separate app so author and approver identities stay
distinct (GitHub rejects self-approvals): `devin-review-pr.yml` runs a
`devin` review pass on same-repo PRs and submits
APPROVE/REQUEST_CHANGES/COMMENT as the reviewer app, authenticated via
secrets `REVIEWER_APP_CLIENT_ID` + `REVIEWER_APP_PRIVATE_KEY`. Drafts
and forks are skipped.

## OpenCode / OpenRouter integration (best practices)

- **Source shared helpers**: `source scripts/opencode-common.sh` before running any task.
- **Build once**: `cargo run -q --manifest-path "$repo_root/rust/script-tools/Cargo.toml" --bin script-tools -- "$@"`; subsequent calls are cheap.
- **Quota monitoring**: run `scripts/opencode-common.sh` → `check_openrouter_quota` and, when using models, `openrouter_hypothetical_cost BEFORE_JSON AFTER_JSON` to estimate out-of-pocket cost.
- **Cost tracking**: snapshot `opencode-stats` before/after a run and report the delta as the run's actual cost (see `docs/OPENROUTER_SESSION_COST.MD`).
- **Notifications**: pipe results through `scripts/send-slack-message` / `send-slack-file` for key usage counters, remaining requests, and free-model exhaustion.
- **Git hygiene**: never rely on git log/commit history to infer requirements; always inspect the current checked-out code.
- **Line endings**: on Linux `\n` is standard; some legacy files still carry `\r\n` — normalize if cross-platform matters.
- *Line endings cleanup*: CRLF (`\r\n`) line endings have been normalized to LF (`\n`) across the repository using `scripts/clean_crlf.py` (Dec 2026).

## Raspberry Pi 3B Godot hardware note

On this repository's Raspberry Pi 3B (aarch64 Debian trixie, Mesa 26.2.8, VC4 V3D 2.1), the native GPU exposes only OpenGL ES 2.0 to EGL. Godot 4's compatibility renderer requires OpenGL ES 3.x, so native GPU initialization fails with `eglCreateContext` error `12293` (`EGL_BAD_ATTRIBUTE`) — this is why the repo's Godot projects are all Godot 3.6/GLES2. See `docs/technical/deploy_targets/raspberry_pi/gles3_vs_gles2/` for the GLES2-vs-GLES3 explanation and the smoke-test details.
