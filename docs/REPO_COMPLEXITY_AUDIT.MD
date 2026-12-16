# Repo complexity audit: reorganization, pre-refactor tests, dead code

Status: **report only** — this document answers the last open item in
`BOT_TASKS.MD`:

> this repo is quickly approaching unmaintainable levels of complexity.
> How can this be reorganized to reduce complexity? What tests can be
> added before a major refactor to ensure everything works afterwards?
> What is potentially dead code that can be removed. make no code
> changes. report findings to docs/

No code, configuration, layout, or CI was changed to produce this file.
Each finding below was measured in the tree (manifest/lockfile counts,
`#[test]` greps, `grep -r` reference checks, `diff -q` on duplicated
workflows) so the follow-up work can be turned into scoped `BOT_TASKS.MD`
items. Complementary plans already in `docs/`:
`CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD` (lint/coverage gates)
and `REDUCE_DUPLICATE_DEPS.MD` (why the shared `rust/Cargo.toml`
workspace exists and what stayed out of it).

## Measured current state

| Metric | Value | Why it matters |
|---|---|---|
| Top-level Rust projects under `rust/` | 35 dirs (+ `misc/fibonacci_lib/`) | Each is a separate build/broken-thing surface |
| `Cargo.toml` manifests | 73 | Members, sub-crates, excluded workspaces |
| `[workspace]` manifests | 18 (incl. the shared one) | 17 workspaces still resolve independently |
| `Cargo.lock` files | 28 | Same dep tree pinned/compiled many times |
| Shared-workspace members | 28 crates (11 games, `core`+`app` pairs) | The one success story; see `REDUCE_DUPLICATE_DEPS.MD` |
| Projects excluded from the shared workspace | 23 | Each keeps its own lockfile + `target/` |
| Godot projects (`project.godot`) | 9, in two layouts | 7 at repo root (`godot_*`, `godot-tetris/`), 2 under `godot/` |
| Dockerfiles | 8, in 4 places | `build-scripts/` (3), `godot/checkers/`, `godot_secure_password_store/`, `rust/othello/`, `rust/{example_godot_extension,secure_password_store}/Dockerfile.android` |
| GitHub workflow files | 7 in `.github/workflows/` + 6 in `example_workflows/` | 3 filenames exist in both places (see duplication below) |
| Rust size | ≈65,000 LOC, ≈750 `#[test]`s | Tests are real but unevenly spread (table below) |
| `docs/*.MD` | 27 files + ~10 root-level `*.MD` | Root has `MISC.MD`, `PROJECT_SUMMARY.MD`, `COST_REDUCTION.MD`, `OPENCODE_RUN_GODOT.MD`, `GIT_LFS.MD` outside `docs/` |

Test spread is the sharpest risk signal — several large crates are
thinly tested relative to their size, which is exactly what makes a
refactor dangerous:

| Project | Rust LOC | `#[test]`s | Note |
|---|---:|---:|---|
| `rust/microphone` | 6,570 | 102 | Best tested; the model to copy |
| `rust/klondike` | 5,705 | 85 | `core/tests/` integration tests, seeded shuffle |
| `rust/checkers` | 7,669 | 53 | Incl. `core/tests/`, network crate |
| `rust/script-tools` | 2,969 | 66 | Slack/OpenCode automation — well covered |
| `rust/othello` | 2,239 | **4** | Thin for its size; logic + ggez + Godot ext |
| `rust/openrouter_chat` | 1,821 | **4** | All in `core/src/secret_store.rs` |
| `rust/secure_password_store` | 611 | **3** | Ships to Android; see nested lockfiles below |
| `rust/voicebank_creator` | 447 | **0** | Pure oto.ini/WAV-trim logic is headless-testable |
| `rust/gba_rust` | 305 | **0** | Bare-metal; compile-check is the test |
| `rust/tetromino_sheet` | 140 | **0** | Experimental sprite generator |
| `rust/example_godot_extension` | 109 | 0 | Template by design |

## Where the complexity actually is

### 1. Workspace fragmentation (the big one)

The shared workspace (`rust/Cargo.toml`, recommendation 1 of
`REDUCE_DUPLICATE_DEPS.MD`) only covers the eleven ggez 0.10 games.
The other 23 entries in its `exclude` list are 17 further `[workspace]`
manifests or standalone packages, each with its own `Cargo.lock` and
`target/` (28 lockfiles total repo-wide). Duplicated resolution is
already visible in miniature: `rust/marbles/core/Cargo.lock` and
`rust/peggle/core/Cargo.lock` are committed lockfiles *inside member
crates of the shared workspace*, where `rust/Cargo.lock` is
authoritative and they pin nothing (dead files — see list below).
`rust/secure_password_store/` has the same disease one level down:
nested `Cargo.lock`s in `core/` and `secure_password_store_godot/`
under its own workspace root.

Consequence: `cargo test` means 18 different invocations, dependency
bumps must be repeated per lockfile, and CI (what exists of it) cannot
gate the repo with one command.

### 2. Two Godot layouts, three naming conventions

- Repo root: `godot-tetris/` (hyphen), `godot_othello/`,
  `godot_openrouter_chat/`, `godot_example_extension/`,
  `godot_crt_warp_shader/`, `godot_secure_password_store/`,
  `godot_tv_static_shader/` (underscore prefix).
- `godot/checkers/`, `godot/marbles/` — the newer, cleaner home.

Every `.gdextension` file embeds a relative path to its Rust build
output, and Dockerfiles/workflows embed Godot project paths, so moves
must be done atomically (path change + all referrers in one commit, or
the Android build silently breaks).

### 3. Duplicated, partly diverged CI definitions

Three workflow filenames exist in both `.github/workflows/` and
`example_workflows/`:

| File | `.github/workflows/` | `example_workflows/` | State |
|---|---|---|---|
| `build-godot-checkers-android.yml` | 127 lines | 127 lines | byte-identical |
| `build-secure-password-store-android.yml` | 213 lines | 213 lines | byte-identical |
| `build-godot-openrouter-chat-android.yml` | 172 lines | 294 lines | **diverged** |

`example_workflows/README.MD` presents the copies as templates, but
with two byte-identical copies and one diverged copy there is no way
to tell which is canonical, and fixes have to be applied twice (or,
as the openrouter-chat case shows, not).

### 4. Cross-project asset coupling by relative-path probing

All five solitaire/card games render cards from one shared set,
`rust/klondike/assets/cards/*.svg`, located at runtime by trying a
chain of relative paths (`rust/klondike/assets/cards/…`,
`../klondike/assets/cards/…`, `../../klondike/assets/cards/…`,
`assets/cards/…` — e.g. `rust/canasta/app/src/render.rs:486`).
This works only from particular working directories, silently
degrades (fallback rendering) when it fails, and makes
`rust/klondike/` a load-bearing directory for four other games.
No other game duplicates the SVG set — good — but the coupling is
implicit and unenforced.

### 5. Repeated ggez front-end boilerplate

Eleven `app` crates carry their own `main.rs` window/input/render
scaffolding (≈10,000 lines across the `app/src/main.rs` files alone;
`checkers/app` and `klondike/app` are 1,510 and 1,211 lines). The
`core`/`app` split is consistent and good, but every front-end
re-invents event handling, screenshot hooks, and asset loading. A
small shared `ggez_app_kit` crate (context setup, key mapping,
asset-dir resolution, screenshot mode) would remove the repetition
without touching game rules.

### 6. Overlapping experiments that share no code

Four chat/network stacks (`rust/p2p_chat`, `rust/sqlite_chat`,
`rust/chat_firebase`, `rust/webrtc_firebase`) plus `checkers/network`
each re-implement framing/rooms/tokens, and there are two speech
libraries: `rust/tts_wrapper` (documented in-repo as the *preferred*
TTS, a wrapper over the `tts` crate) and `rust/speech_synthesis`
(offline espeak-ng port). They are separate experiments on purpose,
but nothing marks which is canonical — `speech_synthesis` currently
has **zero in-repo dependents** (verified by grep over all
`Cargo.toml`s), so a reader cannot tell it apart from live code.

### 7. Documentation scatter

27 topic files in `docs/` plus root-level `MISC.MD`,
`PROJECT_SUMMARY.MD`, `COST_REDUCTION.MD`, `OPENCODE_RUN_GODOT.MD`,
`GIT_LFS.MD`, and a per-project README in almost every crate. There
is no index; `PROJECT_SUMMARY.MD` is already stale (it describes
`rust/othello` as having a "placeholder" Godot project and predates
most of `rust/`). The repo root also carries non-source artifacts:
`rustup-init.exe` (29 KB committed installer binary), `Modelfile`,
and `misc/qwen-*` Ollama experiment files.

## Potentially dead code / files (evidence-checked)

Ranked by confidence. "Delete" items were verified unreferenced;
"review" items need an owner decision, not a bot assumption.

**Safe to delete (verified dead):**

1. `rust/marbles/core/Cargo.lock`, `rust/peggle/core/Cargo.lock` —
   lockfiles inside shared-workspace members; `rust/Cargo.lock` is
   authoritative.
2. `rust/secure_password_store/core/Cargo.lock`,
   `rust/secure_password_store/secure_password_store_godot/Cargo.lock`
   — nested lockfiles under the `secure_password_store` workspace
   root (`rust/secure_password_store/Cargo.toml` has `[workspace]`).
3. `godot-tetris/node_2d.tscn769037829.tmp` — committed Godot editor
   temp file.
4. `rust/openrouter_chat/ggegui/Cargo.toml.orig` — vendored-crate
   patch leftover.
5. `rust/soundboard/SoundboardGodot.gdextension` — orphan: no
   `project.godot`, `.gd`, or config anywhere references
   `SoundboardGodot` (grep-verified). It is also the only
   `.gdextension` file living inside a Rust crate instead of a Godot
   project. Delete the file, or (if a soundboard Godot project is
   planned) move it under a real `godot/soundboard/` project.
6. `rustup-init.exe` — committed installer binary; replace with two
   lines in `README.MD`/setup docs (`rustup-init.exe` download URL).
7. `misc/qwen-35-16`, `misc/qwen-35-32`, `misc/qwen-rust-4b`, root
   `Modelfile` — Ollama model-definition experiments, unreferenced by
   any script (grep-verified). Fold into `docs/` if the notes matter,
   else delete.

**Review-then-decide (probably dead, owner call):**

8. `rust/speech_synthesis/` (468 LOC, 5 tests) — standalone espeak-ng
   port with **no dependents in this repo**; `rust/tts_wrapper` is
   the documented preferred TTS and `golf_kids` speaks through it.
   Keep as an archived research artifact (move to a clearly named
   `archive/` or mark in its README) or delete. Do not leave it
   looking live.
9. `rust/loss/` (90 LOC, 2 tests) — the Loss-meme ASCII-art joke
   crate, with its own workspace + GUI binary. Harmless, but it is
   dead weight by any definition; archive or delete.
10. `rust/tetromino_sheet/` (140 LOC, 0 tests) — experimental
    tetromino sprite-sheet generator, standalone workspace, superseded
    by the shipped tetris work. Archive candidate.
11. Diverged workflow copy `example_workflows/build-godot-openrouter-chat-android.yml`
    (294 lines) vs `.github/workflows/build-godot-openrouter-chat-android.yml`
    (172 lines) — reconcile to one canonical file (see reorganization
    phase 1) rather than deleting blindly; the longer copy may hold
    newer fixes.

**Explicitly NOT dead (verified referenced/purposeful — do not
delete):** `rust/example_godot_extension/` + `godot_example_extension/`
(template pair other extensions are copied from);
`rust/p2p_chat/`, `rust/sqlite_chat/`, `rust/chat_firebase/`,
`rust/webrtc_firebase/` (four distinct experiments; `chat_firebase`
config is reused by checkers online play);
`rust/gba_rust/` (builds a playable `.gba` ROM; needs a compile
check, not deletion); `rust/ggegui` vendoring under
`rust/openrouter_chat/` (patched ggez-0.9 GUI crate);
`misc/fibonacci_lib/` (tested, documented shareable library).

## Tests to add BEFORE a major refactor

Goal: freeze current behavior so a layout/workspace refactor can be
proven equivalent. Ordered by leverage; items 1–3 are the gate,
4–7 protect the boundaries a refactor actually touches.

1. **One-command baseline per workspace, in CI.** `cargo test
   --manifest-path rust/Cargo.toml` (28 member crates) plus
   `cargo test` for each of the 17 standalone workspaces and
   `misc/fibonacci_lib`. Record the green baseline in a tracked
   file; the refactor PR must reproduce it exactly. Add the lint
   gates from `CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD`
   (`fmt --check`, `clippy -D warnings`) at the same time so
   "same tests pass" also means "same warnings".
2. **Golden-move rules tests for thinly-tested cores.**
   - `rust/othello` (4 tests / 2,239 LOC): legal-move generation,
     flip logic, game-over detection on fixed boards.
   - `rust/openrouter_chat/core` (4 tests / 1,821 LOC): everything
     beyond `secret_store` — message/secret handling round-trips
     with a fake transport (see the `microphone` pattern of pure
     logic extracted from hardware front ends).
   - `rust/secure_password_store` (3 tests / 611 LOC): store
     round-trip against a temp dir; this crate ships to Android.
   - `rust/voicebank_creator` (0 tests / 447 LOC): oto.ini
     generation and silence-trimming are pure functions on WAV
     buffers — the cheapest tests in the repo to write.
   - `rust/sqlite_chat` (5 tests / 646 LOC): room create/join and
     message ordering against an in-memory/temp SQLite file.
3. **Determinism tests where RNG/physics drive outcomes.**
   - Games whose `core` lacks a `core/tests/` dir today
     (`canasta`, `marbles`, `peggle`, `racing`): seeded-RNG move
     sequences asserted equal across runs (copy the klondike
     SplitMix64 pattern); peggle/marbles: fixed-timestep simulation
     run N steps → identical final state hash. These are the tests
     that catch behavior drift when front-end code is extracted
     into a shared kit.
4. **Network contract tests.** `checkers/network` move encoding:
   encode→decode round-trip + snapshot of the wire format (the
   format is also spoken by `godot/checkers`, so a silent change
   breaks cross-client play). `chat_firebase` token-refresh logic
   with a mocked HTTP endpoint (expiry rotation at 15 minutes is
   specified behavior and currently untested as logic).
   `webrtc_firebase` signaling-message serde snapshots.
5. **Godot boundary checks.** For each `*_godot` crate: `cargo
   check` (or the existing `build-extensions.yml` Android build)
   must pass before and after; add a headless Godot smoke run
   (`godot --headless --quit` per project) to catch broken
   `.gdextension` paths after any directory move. This is the
   specific safety net for reorganization phase 2 below.
6. **Compile-only checks for the untestable.** `rust/gba_rust`:
   CI job building `gba_pong.gba` and asserting non-trivial size +
   `agb-gbafix` header validity. `rust/tetromino_sheet` (if kept):
   golden SHA-256 of generated PNG.
7. **Extend the screenshot suite** (`build-scripts/capture-ggez-screenshots.sh`,
   `docs/SCREENSHOTS.MD`) to `canasta`, `chess`, `chinese_checkers`,
   `peggle`, `racing`, `scrabble` (whichever lack captures) before
   touching any `app` render code — pixel diffs are the only
   regression signal for front-end extraction.

Not needed: 100% coverage theatre on Godot/ggez glue, vendored
`ggegui`, or audio-hardware paths — compile-clean + smoke-tested is
the right bar there (per the coverage plan's tiering).

## Reorganization proposal (phased, no big-bang)

Each phase is independently shippable and leaves the tree green;
phases 1–2 are where most complexity-per-effort is removed.

**Phase 0 — Freeze.** Land the pre-refactor tests above; get the
`cargo test` baseline tracked in CI. Exit criterion: every workspace
has a recorded green run.

**Phase 1 — Cheap deletions + single source of truth.**
- Delete the 7 verified-dead files/groups listed above (stray
  lockfiles ×4, `.tmp`, `.orig`, orphan soundboard
  `.gdextension`, `rustup-init.exe`, Ollama leftovers).
- Make `example_workflows/` the *only* home of the three Android
  build workflows and have a tiny sync script (or CI check) copy
  them into `.github/workflows/`, reconciling the diverged
  openrouter-chat copy first. One canonical copy, drift impossible.
- Decide `speech_synthesis` / `loss` / `tetromino_sheet`
  (archive under `archive/` or delete) and say so in their READMEs.
Exit criterion: `git grep` finds no `.orig`/`.tmp` files and no
duplicate workflow filenames.

**Phase 2 — One Godot home.** Move the seven root-level Godot
projects under `godot/` (`godot/tetris`, `godot/othello`,
`godot/openrouter-chat`, `godot/example-extension`,
`godot/crt-warp-shader`, `godot/secure-password-store`,
`godot/tv-static-shader`), updating every `.gdextension` relative
path, Dockerfile, and workflow reference in the same commit, gated
by the phase-0 headless smoke runs. Naming becomes uniform
(`godot/<name>`) and "where do Godot projects live" stops being a
question. (`godot-tetris` is the riskiest name — external docs and
the repo name itself reference it; rename last, with redirects in
`README.MD`.)

**Phase 3 — Workspace consolidation round 2.** Group the 17
standalone workspaces by ecosystem, mirroring what worked for the
ggez games (one lockfile, one `target/` per group):
- Godot extensions: `checkers/checkers_godot`, `example_godot_extension`,
  `crt_warp_shader`, `tv_static_shader`, `secure_password_store`
  (cdylibs must not drag `godot` into desktop builds — keep these
  out of the ggez workspace, exactly as today, but share one
  extension workspace).
- Chat/network: `chat_firebase`, `webrtc_firebase`, `p2p_chat`,
  `sqlite_chat` (+ shared framing crate extracted if the phase-0
  contract tests show the duplication is real).
- Audio/music: `tts_wrapper`, `soundboard`, `straycat_wrapper`,
  `voicebank_creator`, `stylophone`, `microphone`.
- Upgrade `tetris` and `openrouter_chat` from ggez 0.9 to 0.10 when
  next touched, then fold them into `rust/Cargo.toml` (they are the
  last ggez holdouts; `REDUCE_DUPLICATE_DEPS.MD` already scoped this).
Exit criterion: lockfile count drops from 28 toward ≤6 and
`cargo test --manifest-path rust/Cargo.toml` covers the games.

**Phase 4 — Shared assets + shared front-end kit.**
- Promote `rust/klondike/assets/cards/` to `rust/assets/cards/` and
  resolve it at compile time (`include_bytes!` via a tiny
  `card_assets` crate, or `rust-embed`), deleting the runtime
  relative-path probing in all five games. Builds stop depending
  on the working directory.
- Extract the repeated ggez scaffolding (context/window setup,
  input mapping, screenshot mode) into a `ggez_app_kit` crate;
  migrate one game (smallest `app`, e.g. `marbles`) behind the
  screenshot-diff gate, then the rest opportunistically.
Exit criterion: no `../../klondike` strings in the tree; at least
one game runs on the shared kit with identical screenshots.

**Phase 5 — Documentation index.** Add `docs/README.MD` (or an
index section in root `README.MD`) tabulating all 27 `docs/*.MD`
plus root-level notes with one-line summaries; move `MISC.MD`,
`PROJECT_SUMMARY.MD`, `COST_REDUCTION.MD`, `OPENCODE_RUN_GODOT.MD`,
`GIT_LFS.MD` under `docs/` (root keeps `README.MD`, `BOT_TASKS.MD`,
`AGENTS.MD`); refresh or retire `PROJECT_SUMMARY.MD` (currently
stale). Per-project READMEs stay where they are — they are the
usage docs — but get linked from the index.

## Sequencing and risk notes

- Do phase 0 before touching *anything*: without the baseline,
  phases 2–4 cannot be proven behavior-preserving, especially the
  Godot moves (paths are embedded in `.gdextension`, Dockerfiles,
  and workflows simultaneously) and the asset-path change.
- `cargo clean` discipline (see `build-scripts/cargo-clean-all.sh`)
  matters more, not less, during phases 1–3; expect large
  `target/` churn and commit lockfile moves separately from code
  moves so bisect stays possible.
- Nothing in phases 1–5 requires changing game rules; the
  `core`/`app` split means the refactor surface is manifests,
  paths, and front-ends — which is why the tests above concentrate
  on cores, wire formats, and build/screenshot gates rather than
  gameplay features.
- Suggested `BOT_TASKS.MD` follow-ups, in order: (1) CI baseline +
  the five thin-core test suites; (2) phase-1 deletions; (3)
  workflow single-source; (4) Godot consolidation; (5) workspace
  round 2; (6) `card_assets` crate; (7) docs index.
