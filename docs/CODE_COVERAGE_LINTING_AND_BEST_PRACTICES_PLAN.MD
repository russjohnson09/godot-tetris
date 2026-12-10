# Plan: code coverage, linting, and best practices across the repo

Status: **plan only** — this document describes how to enforce coverage,
linting, and general best practices across every project in this repository;
it does not change any code, configuration, or CI yet. Each phase below names
its own exit criteria so it can be turned into follow-up `BOT_TASKS.MD`
items (see "Suggested follow-up tasks").

## Goal

- Every Rust workspace in the repo is checked the same way, locally and in
  CI: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, and a coverage report for the pure-logic crates.
- Lint and coverage failures are *ratcheted*: a change may not lower a
  project's current numbers, and thresholds only move up. No big-bang
  cleanup and no 100%-coverage theatre for code that cannot meaningfully be
  unit-tested (Godot glue, audio/microphone hardware, vendored code).
- The checks fit the repo's reality: there is **no single root Cargo
  workspace**. There are ten independent Cargo projects (below), several
  of them Godot GDExtensions, plus five small Godot projects and one Node
  package. Any shared configuration therefore has to be *copied per
  workspace* or referenced per workspace — a root-level config alone does
  nothing.

Acceptance bar: a contributor (human or bot) can run one documented command
per workspace, see the same pass/fail CI will produce, and read one table
in this plan (or its successor baseline report) stating each project's lint
level and coverage floor.

## Current state (measured inventory)

Method: `find rust misc -name Cargo.toml`, counted `#[test]` attributes and
lines in `*.rs` (excluding `target/`), and inspected `.github/workflows/`,
`build-scripts/Dockerfile`, and `AGENTS.MD`. Totals at time of writing:
~13,875 lines of Rust and 148 `#[test]` functions; 282 lines of GDScript in
5 files.

| Project | Shape | Rust LOC (approx.) | Tests | Notes |
|---|---|---:|---:|---|
| `rust/microphone` | workspace: `microphone` lib, `ui` (terminal), `gui` (egui), `a4_virtual_mic` | 5,238 | 84 | Best-tested project; tests even live in the front ends' `main.rs`. Depends on `cpal` (ALSA/WASAPI). |
| `rust/othello` | root package (lib + ggez bin) + `othello_godot` | 2,107 | 4 | Edition 2024, ggez 0.10. Logic tests are thin relative to size. |
| `rust/openrouter_chat` | workspace: `core`, `app` (ggez 0.9), `openrouter_chat_godot`, vendored `ggegui` (patched in) | 1,821 | 4 | All 4 tests are in `core/src/secret_store.rs`. Audit precedent: `CARGO_AUDIT.MD`, `SECURITY_SUMMARY.MD`. |
| `rust/klondike` | workspace: `core` (zero deps), `app` (ggez 0.10) | 1,630 | 20 | Newest project and the model to copy: 20 integration tests in `core/tests/`, seeded shuffle, clean `fmt`/`clippy`. |
| `rust/tetris` | workspace: `tetris_core`, `app` (ggez 0.9), `tetris_godot` | 1,469 | 10 | `cargo fmt --check` currently **fails** (e.g. `app/src/ai.rs`). |
| `rust/soundboard` | root package (lib, `cdylib`+`rlib`) + `soundboard_godot` | 1,087 | 18 | Note-sheet parsing is well tested; audio playback via `rodio`. |
| `rust/tv_static_shader` | standalone `cdylib` GDExtension | 195 | 2 | `rust/tv_static_shader/src/tv_static.gdshader` is the real payload. |
| `rust/tetromino_sheet` | standalone binary/lib using `image` | 140 | 0 | Experimental helper; no tests. |
| `rust/example_godot_extension` | standalone `cdylib` GDExtension | 109 | 0 | Bare-minimum template other extensions copy; 0 tests is largely by design. |
| `misc/fibonacci_lib` | standalone library | 79 | 6 | Tiny and tested; `doctest = false` in its `Cargo.toml`. |

Also in scope, but small: five Godot projects (`godot-tetris/`,
`godot_othello/`, `godot_openrouter_chat/`, `godot_example_extension/`,
`godot_tv_static_shader/`) with `.gdextension` files pointing at the Rust
build outputs, and the root `package.json` (`npm test` runs `node --test`;
there are currently no JS tests).

### What is missing today

| Gap | Evidence | Effect |
|---|---|---|
| No shared lint configuration anywhere | No `[workspace.lints]`/`[lints]` in any `Cargo.toml`; no root `clippy.toml`/`rustfmt.toml` (only the vendored `rust/openrouter_chat/ggegui/rustfmt.toml` with `hard_tabs = true`) | Each project drifts; `AGENTS.MD` rules (no `unwrap()` outside tests, short functions, docs) are enforced by review only. ~86 `unwrap(` and ~74 `expect(` occurrences exist repo-wide, mostly in tests/`main.rs`, but nobody can tell at a glance which are the questionable ones. |
| No pinned toolchain | No `rust-toolchain.toml`; workflows use floating `stable` (`dtolnay/rust-toolchain@stable`, `actions-rust-lang/setup-rust-toolchain`); no `rust-version`/MSRV in any crate | A new stable compiler can turn existing warnings into CI failures (or change `cargo fmt` output, as already visible in `rust/tetris`) with no deliberate decision. |
| No CI test/lint gate | `.github/workflows/` contains `build-extensions.yml` (Android build of `tetris_godot` only), `opencode-implement.yml`, `opencode-review.yml`, `review-othello.yml` (bot runners). None runs `cargo test`, `clippy`, or `fmt` | Breakage is found by the next bot/human run, not by a gate. (Per `AGENTS.MD`, `.github/` must not be modified by the bot — see "CI plan" for the staging route.) |
| No coverage measurement | `cargo llvm-cov`, `cargo tarpaulin`, `cargo nextest`, `cargo deny`, `cargo audit` are not installed/used in CI; the one audit output was pasted into `rust/openrouter_chat/CARGO_AUDIT.MD` | Test counts above are the only quality signal; a 2,107-line project with 4 tests (`othello`) looks identical to a well-tested one until coverage is measured. |
| Mixed editions and front-end versions | `othello`, `klondike`, `openrouter_chat` are edition 2024; the rest are 2021. ggez is 0.10 in `othello`/`klondike` but 0.9 in `tetris`/`openrouter_chat`. `godot = "0.2"` is, by contrast, consistent everywhere | Not a defect to fix urgently, but shared snippets must work on both editions, and version bumps should be opportunistic (when a crate is touched), not drive-bys. |
| Documentation uneven (`missing_docs`) | `rust/microphone` and `rust/soundboard` are heavily documented; `tetris_core`/`klondike_core`/`openrouter_chat_core` have sparse `///` docs on public items | The public API of the shareable libraries — the crates other projects depend on — is least documented where it matters most. |

### What already works — build on it, do not replace it

- **Core/front-end split.** `tetris_core`, `klondike/core`,
  `openrouter_chat/core`, the `microphone` library, and `soundboard` keep
  rules in plain Rust with no Godot/ggez dependency. That is exactly the
  code coverage and clippy can protect; the thin `*_godot` crates and ggez
  `main.rs` files mostly forward state and input.
- **`AGENTS.MD` rules.** "Read target files first", "propagate with `?`,
  avoid `.unwrap()`/`unsafe` outside tests", "no new dependencies unless
  asked", "keep functions short (~15 lines)", "high-level documentation for
  anything added or modified", "verify with `cargo check --tests` /
  `cargo test <name>`". This plan turns those sentences into mechanical
  checks where a tool exists, and leaves the rest as review rules.
- **Lockfiles** exist for all ten projects; keep committing them (binaries
  and `cdylib`s are shipped artifacts, so reproducible resolution matters).
- **The klondike pattern** (`core/tests/game_tests.rs`, seeded SplitMix64
  shuffle instead of a `rand` dependency) and the **microphone pattern**
  (pure logic extracted from hardware front ends and tested there) are the
  templates for new tests.
- **`build-scripts/Dockerfile`** already documents the system dependencies
  (ALSA, SDL, udev via the existing workflows) needed to build everything
  on Ubuntu; CI should reuse that knowledge rather than rediscovering it.
- **Security summaries exist** where they matter (`SECURITY_SUMMARY.MD`,
  `CARGO_AUDIT.MD` in `rust/openrouter_chat`, `rust/tetris/AUDIT.md`), and
  every `unsafe` block in the repo is one of the six required godot-rust
  `unsafe impl ExtensionLibrary` lines — a clean starting point.

## Principles

1. **Tier by testability, not by project.** Pure-logic cores get strict
   lints and coverage floors; Godot/ggez/egui glue gets "compiles clean +
   smoke-tested" and is reported but not floored; vendored code (`ggegui`)
   is excluded entirely.
2. **Ratchet, don't big-bang.** Phase 0 measures; thresholds are set at (or
   just below) the measured baseline and only ever raised. Existing
   warnings become a tracked allowlist of *specific* items, never a blanket
   `#[allow(...)]` blanket. `AGENTS.MD` already forbids silencing warnings
   with `#[allow(...)]` to fix compiler errors — this plan keeps that rule;
   where an exception is genuinely needed it is item-scoped, commented, and
   listed in the baseline report.
3. **Same commands locally and in CI.** One documented command per
   workspace (Appendix A); CI calls the same script. If it passes locally
   on Ubuntu (`godot-4` available) it passes in CI.
4. **No new dependencies by default** (`AGENTS.MD`). Test/dev tooling
   (`cargo-llvm-cov`, `cargo-deny`) is installed as cargo *binaries*/CI
   steps, not added to any project's `[dependencies]`. Any exception (e.g.
   `proptest` later) needs an explicit decision recorded in the baseline
   report.
5. **Preserve public signatures and error types.** Lint fixes refactor
   internals; they do not change a core crate's public API or error type
   unless a task says so.
6. **Windows is a supported target** (Godot console path and
   `build-scripts/Dockerfile.windows` exist), but the automated gate runs
   on Ubuntu first — where `godot-4`, clippy, and llvm-cov are available —
   and Windows builds stay covered by the existing Docker/extension flows.
   Do not add a Windows CI runner until the Linux gate is green (cost and
   runtime).

## Linting and formatting plan

### 1. Pin the toolchain per workspace

Add a `rust-toolchain.toml` at each workspace root (and standalone crate
root) pinning the channel the project is known to build with, plus the
`clippy` and `rustfmt` components. One file per workspace because projects
are independent; contents identical unless a project has a reason to
differ:

```toml
[toolchain]
channel = "stable"
components = ["clippy", "rustfmt"]
```

Do **not** invent an MSRV/`rust-version` yet: once the toolchain is pinned
and CI is green, a later phase can test the oldest supported version (the
edition-2024 crates already require a recent rustc) and only then record
`rust-version` in each `Cargo.toml`.

### 2. Formatting: default `rustfmt`, everywhere, checked not applied silently

- Use rustfmt defaults; do not add a root `rustfmt.toml` unless a concrete
  need appears (the vendored `ggegui` keeps its own `hard_tabs = true` and
  is excluded — it is not a workspace member, only a `[patch.crates-io]`
  path dependency, so `cargo fmt` in `rust/openrouter_chat` does not touch
  it).
- Gate with `cargo fmt --all -- --check`. First run will fail on
  `rust/tetris` (already observed) and possibly others: fix by running
  `cargo fmt --all` once per workspace as its own mechanical commit, verify
  with `cargo test`, and only then enable the check. Formatting commits
  must not mix behaviour changes.

### 3. Clippy/rustc lints via `[workspace.lints]`

Each workspace root `Cargo.toml` gains a `[workspace.lints]` table; each
member gains `[lints] workspace = true`. Standalone crates without a
workspace (`example_godot_extension`, `tv_static_shader`,
`tetromino_sheet`, `fibonacci_lib`) carry the same table directly as
`[lints.rust]`/`[lints.clippy]`. Root-package workspaces (`othello`,
`soundboard`, `microphone`) declare `[workspace.lints]` next to their
existing `[workspace]` table. Suggested starting point (warn-level first;
see tiers):

```toml
# In each workspace root Cargo.toml:
[workspace.lints.rust]
unsafe_code = "warn"            # see context below; not "deny"

[workspace.lints.clippy]
# Correctness/style groups are warn-by-default in clippy; promote the
# repo-relevant ones so `-- -D warnings` in CI actually bites:
all = "warn"
pedantic = "warn"               # Tier A cores only (see tier table)
unwrap_used = "warn"            # AGENTS.MD: no unwrap outside tests
expect_used = "warn"
panic = "warn"
```

Details that matter:

- **`unwrap_used`/`expect_used`/`panic`:** allow them under `#[cfg(test)]`
  (clippy has `allow-unwrap-in-tests` etc. in `clippy.toml`, or a
  `#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]` in
  test modules). In non-test code, every hit is either fixed (`?`,
  `ok_or(...)`, `.expect("invariant: ...")` with lint allowed *locally and
  commented*) or recorded in the baseline allowlist. Existing hits in
  `tetris_core` (`held_piece.unwrap()`, `min().unwrap()` on non-empty
  iterators) are typical "invariant" cases to convert to explicit errors
  or documented `expect`.
- **`unsafe_code`:** all six current uses are the godot-rust
  `unsafe impl ExtensionLibrary` boilerplate in `*_godot` crates. Keep
  `unsafe_code` at `warn` workspace-wide, require a `// SAFETY:` comment
  for any *new* unsafe block, and never raise it to `deny` — the Godot
  extension macro requires it. Tier A cores (no Godot dep) can use `deny`
  because they should have no unsafe at all.
- **`pedantic` is opt-in per tier**, not repo-wide: it flags large amounts
  of idiomatic-but-noisy style in front-end code and would create churn
  without behaviour benefit.
- Add a `clippy.toml` per workspace only when a threshold is needed
  (e.g. `too-many-lines-threshold` aligned with the AGENTS.MD "~15 line
  function" guidance — note that as a *review* guideline signalled by
  clippy's `too_many_lines` at warn level, not a hard gate, since
  generated glue and match-heavy Godot callbacks legitimately exceed it).
- Run with `-D warnings` in CI only after the warn-only phase (below) has
  burned down the baseline list; locally, `cargo clippy --all-targets`
  (without `-D`) is the development command.

### 4. Docs lints (the shareable-library crates)

`AGENTS.MD` requires high-level documentation for added/modified code.
Mechanically: enable `missing_docs = "warn"` (rust) in Tier A core crates
(`tetris_core`, `klondike_core`, `openrouter_chat_core`, `microphone`,
`soundboard`, `fibonacci_lib`) and gate docs with
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`. `microphone` and
`soundboard` already meet a high bar and are the style model; `tetris_core`
and `openrouter_chat_core` are the first cleanup targets, in the same
mechanical-commit style as the fmt pass (docs/comments only, test after).

### 5. Non-Rust projects

- **GDScript (282 lines):** do not over-invest. Adopt `gdformat`/`gdlint`
  (gdtoolkit) at warn level locally if available, and in CI only run the
  Godot headless import/`--check-only`-style smoke check that already
  works with `godot-4` (see CI plan). Fixing the stray committed temp file
  `godot-tetris/node_2d.tscn769037829.tmp` is a one-line housekeeping item
  for the baseline phase.
- **`.gdextension` path checks:** the othello history (extension built but
  "nothing is drawn") shows the failure mode is path drift between
  `Cargo.toml` output and the `.gdextension` file. The CI smoke step
  (headless import of each `godot_*` project) is the enforcement; a
  dedicated path-parity script is a stretch item, not phase 1.
- **Node:** leave `npm test` (`node --test`) as is; there is no JS source
  to lint. Revisit only if JS is added.
- **Shell/Dockerfiles/YAML:** `shellcheck` on `build-scripts/*.sh` and
  YAML syntax validation come free with CI setup; keep them report-only
  initially.

### Lint tiers

| Tier | Crates | rustc/clippy level | `unwrap`/`expect`/`panic` | `missing_docs` | `unsafe_code` |
|---|---|---|---|---|---|
| A — pure cores | `tetris_core`, `klondike_core`, `openrouter_chat_core`, `othello` lib logic, `microphone` lib, `soundboard` lib, `fibonacci_lib` | `all` + `pedantic` = warn → deny in CI after burn-down | warn (allow in tests) | warn → deny | `deny` (othello lib: warn until `render_shared` split is reviewed) |
| B — front ends | ggez `app` bins, `microphone_ui`, `microphone_gui`, `a4_virtual_mic` | `all` = warn | warn, `expect` allowed in `main` startup with comment | allow (bin crates) | warn |
| C — Godot glue | all `*_godot` cdylibs, `example_godot_extension`, `tv_static_shader` | `all` = warn | warn | warn on the exposed node type only | warn (required `ExtensionLibrary` impl) |
| Excluded | vendored `rust/openrouter_chat/ggegui` | upstream's own config | — | — | — |

## Testing and coverage plan

### Tool choice: `cargo-llvm-cov` (primary), `cargo-nextest` (optional later)

| Tool | Verdict for this repo |
|---|---|
| [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) | **Adopt.** Uses LLVM source-based coverage, works on stable with the pinned toolchain, produces `lcov`/`html`/`text` reports, and supports `--fail-under-lines` for the ratchet. Works the same on Linux CI and a developer machine. |
| `cargo-tarpaulin` | Reject as primary: Linux/ptrace-oriented, historically flaky with the native dependencies used here (cpal/rodio/ggez, cdylibs), and another tool to maintain. Revisit only if llvm-cov fails on a specific crate. |
| `cargo-nextest` | Optional phase-5 speedup (parallel test execution, better reporting). Not required for correctness; adopt only if full-repo test time becomes painful. |
| Codecov/uploader | Optional, decision in phase 3: first publish `lcov` as a CI artifact and to the job summary (no external service, no token). Add Codecov only if the maintainer wants history/trend graphs and accepts the external dependency. |

### Coverage tiers and ratchet targets

Percentages are **line coverage of Tier A core crates only**, measured with
`cargo llvm-cov --workspace --lcov` restricted/excluded as below. Front
ends and Godot glue are *reported* (so regressions are visible) but carry
no floor until their logic is extracted into a core (the klondike/
microphone pattern).

| Phase | Floor (Tier A, per core crate) | Enforcement |
|---|---|---|
| 0 — baseline | none (report only) | Publish per-crate numbers in a baseline report (`docs/CODE_COVERAGE_BASELINE.MD`, created by that phase) |
| 1 — ratchet start | `baseline − 2 pts` (absorbs noise, blocks real regressions) | `cargo llvm-cov --fail-under-lines <N>` per core package in CI |
| 2 — raise | 70% lines for mature cores (`klondike_core`, `soundboard`, `microphone` lib, `fibonacci_lib`) | Same flag; numbers in the baseline report are updated in the same PR that raises them |
| 3 — stretch | 80% lines for mature cores; young/thin cores (`othello`, `openrouter_chat/core`, `tetris_core`) get a floor set from their newly measured baseline after gap tests land | Same; review whether a floor for extracted front-end logic (Tier B pure helpers, e.g. microphone `gui`/`ui` test modules) is worthwhile |

Rationale for not demanding 90–100%: the remaining uncovered lines in
these crates are predominantly error-formatting, platform `cfg` branches
(Windows/Android secret stores), and hardware-error paths that need fakes,
not more assertions against the same code. Coverage is a *regression
tripwire*, and the test-gap list below is the real work.

### Exclusions (report, don't floor)

- `rust/openrouter_chat/ggegui/**` — vendored upstream code.
- `**/*_godot/**` — thin GDExtension glue; its logic belongs to, and is
  covered in, the core crate beneath it. The two existing
  `tv_static_shader` tests stay as smoke tests.
- `**/src/main.rs` of ggez/terminal bins — event-loop glue (rendering,
  input forwarding). Pure helpers extracted from them (layout/hit-testing
  as in klondike's `layout.rs`, microphone front-end logic) *are* counted
  once extracted/testable.
- `rust/othello/src/asset_gen.rs` — asset generation with existing
  `#[allow(dead_code)]`; either delete, test, or exclude explicitly with a
  comment in the coverage config. Silent dead code is the thing to avoid.
- Generated/build-script output and `#[cfg(test)]`-only helpers.

Use `.llvm-cov` ignore via `cargo llvm-cov`'s `--ignore-filename-regex`
in the CI command (documented in Appendix A) rather than sprinkling
`#[cfg(not(coverage))]` in source.

### Closing the test gaps (priority order, from the inventory)

1. `rust/othello` (4 tests / 2,107 LOC): add core-logic tests in the
   klondike style — move legality, flipping, game end — by exercising the
   lib without ggez rendering. This is the largest uncovered logic mass.
2. `rust/openrouter_chat/core` (4 tests, all in `secret_store.rs`):
   request/response shaping, provider normalization edge cases, error
   mapping — with the HTTP layer behind the existing client seams and no
   network in tests (mock/fake transport or recorded payloads; never call
   the live OpenRouter/Google APIs in CI, and never require
   `OPENROUTER_API_KEY` for `cargo test`).
3. `rust/tetris/tetris_core` (9–10 tests): rotation/wall-kick table,
   hold-piece, line-clear scoring edge cases; keep the README precedent of
   `// NOTE (potential bug):` comments where behaviour looks questionable.
4. `rust/tetromino_sheet` (0 tests): either add a small golden-file test
   over its sheet generation or record an explicit decision that it is a
   throwaway experiment and exclude it from floors (Tier D).
5. `rust/example_godot_extension` (0 tests): accept as a template; its
   "test" is that every other extension copied from it builds. Record the
   decision; do not invent tests.
6. Hardware-dependent crates (`microphone`, `soundboard`, `a4_virtual_mic`):
   keep the current approach — test the pure parsing/level/note logic
   (already the bulk of their 84+18 tests), fake the device behind the
   existing seams, and mark truly hardware-only checks `#[ignore]` with a
   comment naming the manual procedure (the klondike README's headless
   Xvfb smoke-test recipe is the model for manual GUI verification).

### Test-style conventions to adopt (from AGENTS.MD + existing best code)

- Pure cores: integration tests under `tests/` (klondike model) *or*
  inline `#[cfg(test)]` where already established (microphone, soundboard,
  fibonacci) — don't churn existing layout; new cores start with `tests/`.
- Deterministic: seeded RNG inside the crate (SplitMix64 precedent) rather
  than a `rand` dev-dependency; no wall-clock, network, audio device, or
  Godot runtime in unit tests.
- Tests must pass on the pinned toolchain with no secrets and no display
  server (`cargo test` in headless CI). GUI/Godot verification is a
  separate smoke step (headless import / Xvfb + timeout, as previously
  done for klondike), reported as such — never faked as a unit test.
- Revisit `doctest = false` in `misc/fibonacci_lib`: either enable doctests
  as extra coverage of the documented examples or leave the recorded
  decision why not.

## CI enforcement plan

> Constraint: `AGENTS.MD` says **never modify the `.github` directory**
> (bot runs). So, following the precedent of
> `example_workflows/build-godot-openrouter-chat-android.yml`, the new
> workflow is first staged as **`example_workflows/ci.yml`** with a header
> comment explaining how to activate it. A maintainer copies it to
> `.github/workflows/ci.yml`; until then it is inert documentation that the
> local script mirrors. The bot-implemented phases deliver the configs and
> the example workflow; activation is a human decision.

### Proposed workflow (`.github/workflows/ci.yml`, staged in `example_workflows/`)

- **Triggers:** `pull_request` and `push` to main, with `paths:` filters
  per job (Rust changes → Rust jobs; `godot_*`/`*.gd` changes → Godot smoke
  job) and `concurrency: cancel-in-progress` per ref (review-othello.yml
  already uses this pattern).
- **Matrix, one leg per workspace** (ten legs:
  `rust/tetris`, `rust/othello`, `rust/openrouter_chat`, `rust/klondike`,
  `rust/microphone`, `rust/soundboard`, `rust/example_godot_extension`,
  `rust/tv_static_shader`, `rust/tetromino_sheet`, `misc/fibonacci_lib`),
  each running: install pinned toolchain → `cargo fmt --check` →
  `cargo clippy --all-targets -- -D warnings` → `cargo test` →
  `cargo llvm-cov` (Tier A floors only; others report-only) → upload
  `lcov`/html artifacts. `fail-fast: false` so one broken workspace does
  not hide the rest.
- **System dependencies** reuse what existing workflows/Dockerfiles
  already install on Ubuntu: `libasound2-dev libsdl2-dev libudev-dev
  pkg-config` (cpal/rodio/ggez), `xvfb` only for the optional GUI smoke
  step. No Godot binary is needed for the Rust legs.
- **Godot smoke job** (separate, report-only until green): install
  `godot-4` as `opencode-implement.yml` does, run
  `godot-4 --headless --import` (and `--check-only` script validation where
  supported by 4.7.2) over each `godot_*` project after building the
  matching extension, failing loudly on `.gdextension` path mismatches.
- **Docs job:** `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` for Tier A
  crates (can be a matrix leg alongside clippy once `missing_docs` is on).
- **Scheduled (weekly, not per-PR):** `cargo audit` and `cargo deny check`
  per workspace, plus `cargo outdated` as report-only. Advisory failures
  open/track via the existing bot-review route; they must not block
  unrelated PRs. This replaces the one-off pasted `CARGO_AUDIT.MD` with a
  reproducible check ([cargo-audit](https://github.com/rustsec/cargo-audit),
  [cargo-deny](https://embarkstudios.github.io/cargo-deny/)).
- **Caching/timeouts:** cache `~/.cargo` + per-workspace `target/` via
  `Swatinem/rust-cache` (or `actions/cache`), `timeout-minutes` per leg
  (15 is the precedent in `review-othello.yml`; llvm-cov legs get more),
  pinned action versions consistent with the existing workflows
  (`actions/checkout@v4/v6` — pick one and note it).
- **Permissions:** `contents: read` (the android example workflow already
  follows this); the job never writes to the repo.

### Local mirror (the actual daily enforcement)

CI is the backstop; the local script is the gate developers/bots run
before pushing. Add `scripts/check.sh` at the repo root (Ubuntu; document
the PowerShell equivalents for Windows in the script header and in
`docs/CODE_COVERAGE_BASELINE.MD`):

```bash
#!/usr/bin/env bash
# Usage: scripts/check.sh [workspace-dir ...]   (default: all ten projects)
# Runs, per workspace: cargo fmt --all -- --check,
#   cargo clippy --all-targets -- -D warnings, cargo test,
#   and (Tier A only) cargo llvm-cov with the recorded floor.
```

Plus a short "Checking your change" section appended to `AGENTS.MD`'s
spirit — implemented as a docs section in the baseline report, since
`AGENTS.MD` itself is maintainer-owned: the exact commands from
Appendix A. A pre-commit hook (`pre-commit`/lefthook) is explicitly
**optional/stretch**: hooks that run full workspace builds frustrate more
than they catch; if adopted, limit it to `cargo fmt --check` on staged
workspaces.

## Dependency and security hygiene

- **`cargo-deny`** (`deny.toml` per workspace, shared template): licenses
  (the repo mixes ISC/MIT/Apache-2.0 via dependencies — allowlist
  deliberately), bans (flag duplicate `ggez 0.9` vs `0.10` lines as
  *informational* until the opportunistic alignment happens; deny known
  yanked crates), advisories (same source as `cargo audit`).
- **`cargo audit`** weekly (above), output to the job summary; a checked-in
  snapshot (like today's `CARGO_AUDIT.MD`) only when a human wants a record.
- **`cargo outdated`** report-only in the scheduled job. Upgrades stay
  one-workspace-at-a-time tasks (AGENTS.MD: no new dependencies unasked) —
  vendored `ggegui` and `godot = "0.2"` pins are upgrade decisions, not
  lint fixes.
- **Secrets:** `.env` is already git-ignored and `secret_store` is the
  tested storage path; add `gitleaks` (or equivalent) as a report-only CI
  step in phase 4. No test may require a real API key (see gap #2).
- **`unsafe` inventory:** six `ExtensionLibrary` impls, all required.
  Rule going forward: any new `unsafe` needs a `// SAFETY:` comment and,
  in Tier A, is a review blocker.

## General best practices (beyond the tools)

These codify what `AGENTS.MD` and the best existing projects already do;
phase tasks should reference them rather than re-litigate:

1. **Keep the core/front-end split for new projects** (klondike is the
   template). New logic goes in the dependency-free core; front ends stay
   thin enough to be smoke-tested but not coverage-floored.
2. **Short, single-purpose functions** (~15 lines guideline, AGENTS.MD);
   clippy `too_many_lines` at warn level is the tripwire, splitting is the
   fix — not an `#[allow]`.
3. **Errors:** `Result` + `?`, existing error types preserved; the
   `unwrap_used` burn-down (phase 1) converts invariant `unwrap()`s to
   typed errors or documented `expect`s. No new `thiserror`-style
   dependency without an explicit decision.
4. **Opportunistic alignment:** when a crate is already being touched for
   another reason, bump it to edition 2024 and the current ggez line and
   say so in the summary. Never as a standalone drive-by across all ten
   projects.
5. **Docs:** every project has (or gains, when touched) a `README.MD` with
   build/run/test commands — the current per-project READMEs are uniformly
   good and are the reason this plan can be written from evidence. New
   public items in Tier A get `///` docs (`missing_docs` enforces).
6. **No leftover TODO/FIXME debt:** currently zero `TODO`/`FIXME` markers
   in Rust/GDScript sources — keep it that way; a tracked idea goes to
   `BOT_TASKS.MD` or a docs plan, not a code comment. (Stale bot-instruction
   text sitting in `rust/tetris/AUDIT.md` is a phase-0 housekeeping fix:
   either it becomes a real audit record or it is removed.)
7. **Lockfiles stay committed** for all ten projects; `cargo update` is a
   deliberate, tested change, never part of a lint-fix commit.
8. **Stretch (phase 5, only if the basics are green):** `cargo-nextest`
   for test speed; `cargo-mutants` on Tier A cores only (mutation score is
   a better quality signal than line coverage once floors exist);
   `cargo-fuzz` harnesses for the parsers that already exist
   (`soundboard` note sheets, `openrouter_chat` JSON, microphone level
   parsing). Each needs its own task and dependency decision.

## Phased roadmap

Each phase is sized to be one or a few `BOT_TASKS.MD` items, in dependency
order. Do not start a phase before the previous one's exit criteria hold.

### Phase 0 — Baseline (measure, don't fix)

- [ ] Run Appendix A commands for all ten projects; record per-workspace:
      fmt status, clippy warning count by lint, `cargo test` result/count,
      llvm-cov line % for Tier A crates.
- [ ] Write `docs/CODE_COVERAGE_BASELINE.MD` with that table, the
      `unwrap`/`expect`/`panic`/`unsafe` inventory, and the per-crate
      coverage floors (phase-1 values = baseline − 2 pts).
- [ ] Housekeeping in the same pass: remove
      `godot-tetris/node_2d.tscn769037829.tmp`; resolve the stray
      bot-instruction content of `rust/tetris/AUDIT.md`.
- **Exit criteria:** baseline report merged; every number reproducible by
  re-running Appendix A. No source behaviour changed.

### Phase 1 — Formatting + lint config (warn-only)

- [ ] `cargo fmt --all` per workspace (mechanical commits, tests after
      each), worst offender `rust/tetris` first.
- [ ] Add `rust-toolchain.toml` per workspace; add `[workspace.lints]`
      (+ member `[lints] workspace = true`, or the standalone equivalent)
      per the tier table, all at `warn`.
- [ ] Add `scripts/check.sh` (fmt/clippy/test legs; coverage leg reads
      floors from the baseline report) and verify it end-to-end locally.
- [ ] Burn down `unwrap_used`/`expect_used`/`panic` in Tier A to zero
      outside `#[cfg(test)]`, or to a named, commented allowlist in the
      baseline report; enable `missing_docs` (warn) on Tier A and fix
      `tetris_core`/`openrouter_chat_core` docs.
- **Exit criteria:** `scripts/check.sh` runs clean (warnings allowed only
  where allowlisted) on all ten projects; `cargo test` green everywhere;
  public signatures unchanged.

### Phase 2 — CI gate (staged, then activated)

- [ ] Stage `example_workflows/ci.yml` per the CI plan above, calling
      `scripts/check.sh`-equivalent commands (not a divergent copy).
- [ ] Maintainer reviews and copies it to `.github/workflows/ci.yml`
      (bot cannot do this step); branch protection/`paths` triggers set.
- [ ] Promote Tier A clippy from warn to `-D warnings` in CI (the script
      already passes `-D warnings`; phase 1 must have made that true).
- **Exit criteria:** a PR touching Rust runs fmt+clippy+test per affected
  workspace and fails on regression; unrelated workspaces are skipped or
  green.

### Phase 3 — Coverage floors + gap tests

- [ ] CI runs `cargo llvm-cov`; Tier A legs enforce
      `--fail-under-lines` at phase-1 floors. `lcov`+html uploaded as
      artifacts; summary table posted to the job summary. Codecov only by
      explicit maintainer decision.
- [ ] Gap tests in the priority order above (othello logic,
      openrouter_chat core shaping, tetris_core edge cases), each task
      raising that crate's floor in the baseline report in the same change.
- **Exit criteria:** every Tier A crate has a floor ≥ its baseline and at
  least the gap tests from items 1–3 merged; floors ratcheted once.

### Phase 4 — Dependency/security automation

- [ ] `deny.toml` per workspace (shared template), `cargo-deny` +
      `cargo audit` weekly scheduled workflow, `cargo outdated`
      report-only, secrets scan report-only.
- [ ] Godot smoke job promoted from report-only to required once it passes
      reliably on all five `godot_*` projects.
- **Exit criteria:** scheduled runs exist and their first outputs are
  triaged into tasks (not ignored); no advisory is silently suppressed.

### Phase 5 — Stretch (only with phases 0–4 green)

- [ ] `cargo-nextest` if test time hurts; `cargo-mutants` spot checks on
      Tier A cores; fuzz harnesses for existing parsers; `gdformat`/
      `gdlint` for GDScript; Dependabot for GitHub Actions (cargo
      Dependabot across ten workspaces is noisy — decide explicitly).
- **Exit criteria:** each item adopted by its own task with a recorded
  cost/benefit; none adopted by default.

## Suggested follow-up tasks (paste into BOT_TASKS.MD)

```text
- [ ] Phase 0 of docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD: measure fmt/clippy/test/llvm-cov for all ten Cargo projects and write docs/CODE_COVERAGE_BASELINE.MD with per-crate coverage floors (baseline - 2) and the unwrap/expect/unsafe inventory; remove godot-tetris/node_2d.tscn769037829.tmp and resolve rust/tetris/AUDIT.md stray content. No behaviour changes.
- [ ] Phase 1 of docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD: run cargo fmt per workspace (rust/tetris first), add rust-toolchain.toml and [workspace.lints] per tier table (warn-only), add scripts/check.sh, burn down Tier A unwrap/expect/panic outside tests, enable missing_docs on Tier A cores. Verify cargo test per workspace.
- [ ] Stage example_workflows/ci.yml from docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD (per-workspace matrix: fmt, clippy -D warnings, test, llvm-cov report; weekly audit/deny). Do not modify .github.
- [ ] Add othello core-logic tests (klondike style) and raise rust/othello coverage floor in docs/CODE_COVERAGE_BASELINE.MD per the coverage plan.
- [ ] Add openrouter_chat core tests (request/response shaping, provider normalization, error mapping; no network, no API keys) and raise its coverage floor.
- [ ] Add tetris_core edge-case tests (wall kicks, hold, scoring) with NOTE(potential bug) comments where behaviour looks questionable, per the coverage plan.
```

## Risks, non-goals, and open decisions

- **Risk: enforcement theatre.** Floors/lints nobody reads become noise.
  Mitigation: floors live in one baseline doc, CI surfaces one summary
  table, and phase exits require the numbers to move — not just the tools
  to exist.
- **Risk: bot churn.** `opencode-implement` executes one task per run;
  phases are therefore split above into single-workspace-sized tasks.
  Mechanical commits (fmt/docs) must stay separate from behaviour commits
  or review becomes impossible.
- **Risk: CI cost/time.** Ten workspace legs, several building ggez/cpal.
  Mitigation: path filters, caching, per-leg timeouts; measure phase-2
  runtime before adding legs (Godot smoke, Windows).
- **Non-goals:** 100% coverage; linting vendored `ggegui`; rewriting
  front ends to satisfy pedantic; changing public APIs or error types;
  adding production dependencies for test tooling; modifying `.github/`
  from the bot.
- **Open decisions for the maintainer:** (1) Codecov vs artifacts-only;
  (2) exact phase-3 floor numbers after baseline; (3) `cargo-nextest` and
  pre-commit hook adoption; (4) Windows CI runner; (5) Dependabot.
  Defaults in this plan are chosen so "no decision" still lands on the
  safe option (artifacts-only, Linux-only, no hooks).

## Appendix A — Command cheat sheet (per workspace dir)

```bash
# Toolchain is pinned by rust-toolchain.toml (phase 1); install tools once:
cargo install cargo-llvm-cov cargo-deny cargo-audit   # or CI-provisioned

cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings        # phase 1: without -D
cargo test
cargo llvm-cov --workspace --lcov --output-path lcov.info
cargo llvm-cov --workspace --fail-under-lines <floor-from-baseline>  # Tier A
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps   # Tier A
cargo deny check && cargo audit                  # scheduled/weekly
```

Godot smoke (per `godot_*` project, after building its extension):
`godot-4 --headless --import --path <project>` and a short headless run
with a timeout, following the klondike Xvfb recipe in
`rust/klondike/README.MD` where a display is required.

## Appendix B — Config snippets (proposals, not yet applied)

```toml
# rust-toolchain.toml (each workspace root)
[toolchain]
channel = "stable"
components = ["clippy", "rustfmt"]
```

```toml
# [workspace.lints] in each workspace root Cargo.toml; members then use
# [lints] workspace = true. Standalone crates use the same tables directly.
[workspace.lints.rust]
missing_docs = "warn"      # Tier A only; delete for Tier B/C bins
unsafe_code = "warn"       # Tier A cores: "deny"

[workspace.lints.clippy]
all = "warn"
pedantic = "warn"          # Tier A only
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

```toml
# clippy.toml (only where a threshold is actually needed), e.g.:
allow-unwrap-in-tests = true
allow-expect-in-tests = true
too-many-lines-threshold = 60   # review tripwire, not a hard gate
```

`deny.toml` starts from cargo-deny defaults plus an explicit license
allowlist for this repo (ISC/MIT/Apache-2.0/BSD-family as already pulled
in) and duplicate-version warnings for `ggez`; exact contents come from
the phase-0/4 inventories, not from copying another project's file blindly.

## Sources

- Clippy lint groups and configuration:
  <https://doc.rust-lang.org/clippy/> and
  <https://doc.rust-lang.org/clippy/lint_configuration.html>
- Cargo workspace lints: <https://doc.rust-lang.org/cargo/reference/workspaces.html>
- Coverage: <https://github.com/taiki-e/cargo-llvm-cov>
- Supply chain: <https://github.com/rustsec/cargo-audit>,
  <https://embarkstudios.github.io/cargo-deny/>
- Repo-local precedents: `AGENTS.MD` rules; `rust/klondike/README.MD`
  (headless smoke test, core/app split); `rust/openrouter_chat/CARGO_AUDIT.MD`
  and `SECURITY_SUMMARY.MD`; `.github/workflows/opencode-implement.yml` and
  `build-extensions.yml` (system deps, toolchain actions);
  `build-scripts/Dockerfile` (Ubuntu dependency set);
  `example_workflows/build-godot-openrouter-chat-android.yml` (staging
  pattern for workflows this bot may not install directly).





