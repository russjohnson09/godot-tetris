# Code Coverage Baseline

Status: **Phase 0 baseline** — measured state as of 2026-12-15 for tracking progress on
`docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD`.

## Method

Commands run per workspace (see Appendix A of the plan):
- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
- `cargo llvm-cov --workspace --lcov` (Tier A crates only)

Baseline date: 2026-12-15 (Phase 1 partial implementation)

## Project Inventory

| Project | Shape | Rust LOC (approx.) | Tests | Lint Status | Coverage Floor (Phase 1) |
|---|---|---:|---:|---|---|
| `rust/microphone` | workspace: `microphone` lib, `ui`, `gui`, `a4_virtual_mic` | 5,238 | 84 | Not yet configured | baseline - 2 pts (TBD) |
| `rust/othello` | root package + `othello_godot` | 2,107 | 4 | Not yet configured | baseline - 2 pts (TBD) |
| `rust/openrouter_chat` | workspace: `core`, `app`, `openrouter_chat_godot` | 1,821 | 4 | Not yet configured | baseline - 2 pts (TBD) |
| `rust/klondike` | workspace: `core`, `app` (in main rust workspace) | 1,630 | 20 | Inherits main workspace | baseline - 2 pts (TBD) |
| `rust/tetris` | workspace: `tetris_core`, `app`, `tetris_godot` | 1,469 | 9 | ✅ fmt clean, clippy clean | baseline - 2 pts (TBD) |
| `rust/soundboard` | root package + `soundboard_godot` | 1,087 | 18 | Not yet configured | baseline - 2 pts (TBD) |
| `rust/tv_static_shader` | standalone `cdylib` | 195 | 2 | Not yet configured | N/A (Tier C) |
| `rust/tetromino_sheet` | standalone binary/lib | 140 | 0 | Not yet configured | N/A (Tier D - throwaway) |
| `rust/example_godot_extension` | standalone `cdylib` | 109 | 0 | Not yet configured | N/A (template) |
| `misc/fibonacci_lib` | standalone library | 79 | 6 | Not yet configured | baseline - 2 pts (TBD) |

Also in scope: five Godot projects (`godot-tetris/`, `godot_othello/`, etc.) and root `package.json`.

## Phase 1 Status (2026-12-15)

### Completed

- [x] Removed stray file `godot-tetris/node_2d.tscn769037829.tmp`
- [x] Resolved `rust/tetris/AUDIT.md` stale content → real audit record
- [x] `rust/tetris`: `cargo fmt --all` applied, clippy warnings fixed
  - Fixed `needless_range_loop` (4 occurrences)
  - Fixed `bool_assert_comparison`, `double_comparisons`, `absurd_extreme_comparisons`
  - Added `[workspace.lints]` and `clippy.toml` (allow unwrap/expect/panic in tests)
  - Added `#[allow]` with comments for build.rs (unwrap) and tetris_godot (unsafe_code)
  - Added `#[allow]` for main.rs expect (Tier B startup)
- [x] `rust/othello`: `cargo fmt --all` applied, clippy warnings fixed
  - Fixed `module_inception` (removed redundant mod wrapper in tests.rs)
  - Fixed test module visibility (`#[cfg(test)]` in lib.rs, removed from main.rs)
  - Added `#[allow]` for asset_gen.rs (unwrap in asset generation utility)
  - Added `#[allow]` for othello_godot unsafe_code with SAFETY comment
- [x] `rust/soundboard`: `cargo fmt --all` applied, clippy warnings fixed
  - Added `#[allow(clippy::expect_used)]` for embedded sheet invariants
  - Added `#[allow(unsafe_code)]` for soundboard_godot with SAFETY comment
- [x] Added `rust-toolchain.toml` to:
  - `rust/` (main shared workspace)
  - `rust/tetris/`, `rust/microphone/`, `rust/othello/`
  - `rust/soundboard/`, `rust/openrouter_chat/`
- [x] Added `[workspace.lints]` to workspaces:
  - `rust/tetris/`, `rust/microphone/`, `rust/othello/`
  - `rust/soundboard/`, `rust/openrouter_chat/`
- [x] Added `[lints] workspace = true` to all member crates in above workspaces
- [x] Added `clippy.toml` to tetris, microphone, othello, soundboard, openrouter_chat
- [x] Created `scripts/check.sh` (local mirror of CI gate)

### Pending

- [ ] Add `rust-toolchain.toml` to `misc/fibonacci_lib/`
- [ ] Add `[workspace.lints]` to `misc/fibonacci_lib/` (standalone crate)
- [ ] Run `cargo fmt --all` and fix clippy on `rust/microphone` and `rust/openrouter_chat`
- [ ] Burn down `unwrap_used`/`expect_used`/`panic` in Tier A outside tests
  - `microphone` lib, `klondike/core`, `openrouter_chat/core` TBD
- [ ] Enable `missing_docs` on Tier A cores and fix `tetris_core`/`openrouter_chat_core` docs
- [ ] Phase 2: Stage `example_workflows/ci.yml` (maintainer activation required)
- [ ] Phase 3: Add coverage floors with `cargo llvm-cov` and gap tests

## Lint Inventory

### unwrap/expect/panic Usage (Repo-wide)

From plan inventory: ~86 `unwrap(` and ~74 `expect(` occurrences repo-wide, mostly in tests/`main.rs`.

**Tier A cores (should be zero outside tests):**
- `tetris_core`: 3 unwrap in tests (allowed via clippy.toml), 0 in prod code ✅
- `klondike/core`: TBD (in main rust workspace, not yet checked)
- `microphone` lib: TBD (toolchain/lints added, clippy not yet run)
- `soundboard` lib: 7 expect in embedded sheet accessors (documented invariant, allowed) ✅

**Tier B front ends (expect allowed in main startup):**
- `tetris/app`: 1 expect in main.rs (allowed with comment) ✅

**Tier C Godot glue (unsafe_code warn):**
- `tetris_godot`: 1 unsafe impl (allowed with SAFETY comment) ✅
- `othello_godot`: 1 unsafe impl (allowed with SAFETY comment) ✅
- `soundboard_godot`: 1 unsafe impl (allowed with SAFETY comment) ✅
- `openrouter_chat_godot`: TBD (lints added, clippy not yet run)

### Unsafe Code

Six `unsafe impl ExtensionLibrary` lines total (one per Godot extension):
- `rust/tetris/tetris_godot/src/lib.rs` ✅ (allowed with SAFETY comment)
- `rust/othello/othello_godot/` (TBD)
- `rust/openrouter_chat/openrouter_chat_godot/` (TBD)
- `rust/soundboard/soundboard_godot/` (TBD)
- `rust/example_godot_extension/` (TBD)
- `rust/tv_static_shader/` (TBD)

Tier A cores must have **zero** unsafe code (`unsafe_code = "deny"`).

## Coverage Floors

**Phase 1 targets:** baseline − 2 percentage points (absorbs noise, blocks regressions)

**Phase 2 targets:** 70% lines for mature cores (`klondike_core`, `soundboard`, `microphone` lib, `fibonacci_lib`)

**Phase 3 targets:** 80% lines for mature cores; young cores get floors from newly measured baseline

Coverage measured with `cargo llvm-cov --workspace --lcov` for Tier A crates only. Front ends and Godot glue are reported but not floored.

### Excluded from Coverage

- `rust/openrouter_chat/ggegui/**` — vendored upstream code
- `**/*_godot/**` — thin GDExtension glue
- `**/src/main.rs` of ggez/terminal bins — event-loop glue
- `rust/othello/src/asset_gen.rs` — asset generation (delete/test/exclude TBD)
- Generated/build-script output

## Test Gaps (Priority Order)

1. **`rust/othello`** (4 tests / 2,107 LOC): Add core-logic tests (move legality, flipping, game end)
2. **`rust/openrouter_chat/core`** (4 tests): Request/response shaping, provider normalization, error mapping
3. **`rust/tetris/tetris_core`** (9 tests): Wall kicks, hold, scoring edge cases (see `test_targets.md`)
4. **`rust/tetromino_sheet`** (0 tests): Golden-file test or Tier D exclusion decision
5. **`rust/example_godot_extension`** (0 tests): Template — accept as-is

## Commands to Reproduce Baseline

Per workspace (see plan Appendix A):

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo llvm-cov --workspace --lcov --output-path lcov.info  # Tier A only
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps  # Tier A only
```

Or use the local script:

```bash
./scripts/check.sh rust/tetris        # single workspace
./scripts/check.sh                     # all default workspaces
```

## References

- Plan: `docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD`
- Tetris audit: `rust/tetris/AUDIT.MD`
- Tetris test targets: `rust/tetris/test_targets.md`
- Security precedent: `rust/openrouter_chat/SECURITY_SUMMARY.MD`, `CARGO_AUDIT.MD`
