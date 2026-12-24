# Code Coverage, Linting & Best Practices Plan

This document records the plan for running code coverage, linting, and best-practice checks across the Rust workspace. It is the authoritative reference for CI gating, per-crate lint configuration, and the roadmap for raising quality floors.

> **Last updated:** December 2026 (Phase 1 ✅, Phase 2, Phase 3 pending)

## Plan

| Phase | Goal | Status | Reference |
|---|---|---|---|
| **Phase 1** | — `cargo fmt --all -- --check` passing — `cargo clippy --all-targets -- -D warnings` running per workspace — `cargo test --workspace` executing all unit/integration tests | In progress — `tetris` workspace `cargo fmt --check` passes after the `ai.rs` Phase 1 fix (see `rust/tetris/AUDIT.md`) |
| **Phase 2** | Enable Tier A clippy lints (`pedantic`) for `tetris_core` — enforce `missing_docs` on all public API — add `cargo deny check` per schedule | Planned |
| **Phase 3** | — Add missing unit tests from `test_targets.md` into `tetris_core` — raise coverage floor (currently 9 tests) — add doc-tests for all `#[doc]`-annotated public items | Planned |
| **Phase 4** | — Run `cargo audit` and `cargo deny check` on a regular schedule — harden `unsafe_code` restrictions — verify no new high/critical CVEs in workspace deps | Planned |

## Lint Status per Crate

| Crate | `cargo fmt` | clippy `all` | clippy `unwrap_used` | clippy `expect_used` | clippy `panic` | `unsafe_code` | Notes |
|---|---|---|---|---|---|---|---|
| **ggez workspace members** (`canasta`, `checkers`, `chess`, `chinese_checkers`, `golf`, `mancala`, `math_quiz`, `marbles`, `peggle`, `pyramid`, `racing`, `scrabble`, `spider_solitaire`, `tower_of_hanoi`, `tripeaks`, `wine_glasses`, `klondike/*`) | ✅ passing | ✅ all=warn | ✅ warn | ✅ warn | ✅ warn | ✅ warn | Lints declared in each workspace root's `[workspace.lints]` (previously `rust/Cargo.toml`, now each `rust/<game>/Cargo.toml`); members opt in via `[lints] workspace = true`. `rust/clippy.toml` allows unwrap/expect/panic in `#[test]`/`#[cfg(test)]` code only. `klondike/*` overrides to `deny` per crate. |
| `tetris_core` | ✅ passing | ✅ all=warn | ✅ warn | ✅ warn | ✅ warn | ✅ warn | **Tier A** crate; see `rust/tetris/clippy.toml` and `rust/tetris/AUDIT.md` |
| `app` (ggez front ends) | ✅ passing | ✅ all=warn | ✅ warn | ✅ warn | ✅ warn | ⚠️ required for GDExtension | Some warnings silenced in test-only `clippy.toml` |
| `*_godot` (GDExtensions) | ⚠️ passing (phase-dependent) | ✅ all=warn | ✅ warn | ✅ warn | ✅ warn | ✅ warn | `unsafe_code` required by godot-rust; keep at module level only |
| `openrouter_chat` | ✅ passing | ✅ all=warn | ✅ warn | ✅ warn | ✅ warn | ⚠️ | Requires API key for runtime; lint checks run on CI only |

## Formatting

Run on the entire repo (or a specific workspace):

```bash
cargo fmt --all -- --check      # exits non-zero if formatting differs
```

- Repo default: 4-space indentation, no tabs.
- **Exception:** `rust/openrouter_chat/ggegui/` carries a local `rustfmt.toml` with `hard_tabs = true` due to legacy formatting. No new `rustfmt.toml` files should be added without a clear reason and review approval.

## Clippy

Run per-workspace:

```bash
cargo clippy --all-targets -- -D warnings
```

- `all = "warn"` is the minimum for all workspace members; each workspace root gets it via its own `[workspace.lints]` (see `docs/technical/CLIPPY_TOML.MD`).
- **Tier A** crates (core game logic like `tetris_core`) should also enable `pedantic` warnings.
- Known warnings that are tolerated with per-workspace `clippy.toml` exceptions (tests only):
  - `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests`
- The test exemptions cover `#[test]` functions and `#[cfg(test)]` code only — helper functions in `tests/` files are linted normally.
- Never suppress warnings with `#[allow(...)]` on production code — fix the root cause instead (see root `AGENTS.MD`, step 7).

## Test Coverage

- Every workspace should have `cargo test --workspace` passing.
- Per the tetris audit: **9 tests** in `tetris_core`, with 8 identified gaps in `test_targets.md`.
- Roadmap: close each `test_targets.md` item (one per cycle), then raise a coverage floor (e.g., 80% on core crates).
- Add doc-tests (`#[doc]`) on all public API items; these are checked by `cargo test --document-attributes`.

### Coverage reports

- `scripts/rust-coverage.sh [workspace-dir ...]` generates LCOV + HTML
  reports with `cargo-llvm-cov` (install via
  `cargo install cargo-llvm-cov --locked`). It runs each workspace's
  instrumented test suite once (`--no-report`) and renders both formats
  from the cached profile data. Output lands in `coverage/<workspace>/`
  (`lcov.info` + `html/index.html`); override the root with
  `COVERAGE_OUT`.
- The `rust-coverage` job in `.github/workflows/test.yml` runs the same
  workspace set as the `rust` test job and uploads `coverage/` as the
  `rust-coverage` workflow artifact (14-day retention). It is not a
  merge gate — coverage floors (`--fail-under-lines` style thresholds)
  are a Phase 3+ decision.
- Excluded: `rust/gba_rust` (bare-metal target, no host-runnable tests)
  and crates needing hardware/secrets to build or test.

## Security

- Periodically run `cargo audit` to detect vulnerable dependencies.
- Run `cargo deny check` for license compliance and vulnerability scanning.
- See `rust/openrouter_chat/SECURITY_SUMMARY.MD` for precedent.

## References

- `rust/tetris/AUDIT.md` — tetris-specific lint coverage and recommendations
- `scripts/check.sh` — local mirror of the CI gate (fmt + clippy + tests)
- `rust/tetris/FIX.md` — test-driven fix process: pick first unchecked item from `test_targets.md`
- `rust/tetris/test_targets.md` — 8 unchecked behaviors with potential bug notes
- `AGENTS.MD` — monorepo-wide coding best practices
- `rust/tetris/clippy.toml` — tetris crate clippy exception flags (tests-only)
- `rust/clippy.toml` — ggez workspace clippy exception flags (tests-only)
- `docs/technical/CLIPPY_TOML.MD` — clippy.toml reference and lint-level conventions
- `scripts/rust-coverage.sh` — cargo-llvm-cov coverage report generator
- `rust/openrouter_chat/SECURITY_SUMMARY.MD` — precedent security summary
