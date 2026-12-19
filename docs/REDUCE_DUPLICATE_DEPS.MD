# Reduce Duplicate Dependencies — Workspace Consolidation

This document describes the consolidation of eleven independent ggez 0.10 board/card game crates into a single shared workspace at `rust/Cargo.toml`.

## Problem (Before Consolidation)

Before `rust/Cargo.toml` existed, each of these eleven projects was its own Cargo workspace with its own `Cargo.lock` and `target/` directory:

| Project | Old Workspace |
|---|---|
| `rust/canasta` | `rust/canasta/Cargo.toml` |
| `rust/checkers` | `rust/checkers/Cargo.toml` |
| `rust/chess` | `rust/chess/Cargo.toml` |
| `rust/chinese_checkers` | `rust/chinese_checkers/Cargo.toml` |
| `rust/golf` | `rust/golf/Cargo.toml` |
| `rust/klondike` | `rust/klondike/Cargo.toml` |
| `rust/mancala` | `rust/mancala/Cargo.toml` |
| `rust/marbles` | `rust/marbles/Cargo.toml` |
| `rust/peggle` | `rust/peggle/Cargo.toml` |
| `rust/pyramid` | `rust/pyramid/Cargo.toml` |
| `rust/tripeaks` | `rust/tripeaks/Cargo.toml` |

The **same** `ggez 0.10.0` (and `resvg`/`image`/...) dependency tree was downloaded and compiled **eleven times over** — wasting CI minutes, disk space, and developer time.

## Solution (After Consolidation)

Created `rust/Cargo.toml` as a single workspace manifest that includes all eleven projects' `core`, `app`, and `klondike/update_cards` crates as members:

```toml
# rust/Cargo.toml (excerpt)
[workspace]
resolver = "2"
members = [
    "canasta/app",
    "canasta/core",
    "checkers/core",
    "checkers/network",
    "checkers/app",
    "chess/core",
    "chess/app",
    "chinese_checkers/core",
    "chinese_checkers/app",
    "golf/core",
    "golf/app",
    "klondike/core",
    "klondike/app",
    "klondike/update_cards",
    "mancala/core",
    "mancala/app",
    "math_quiz/core",
    "math_quiz/app",
    "marbles/core",
    "marbles/app",
    "racing/core",
    "racing/app",
    "peggle/core",
    "peggle/app",
    "pyramid/core",
    "pyramid/app",
    "spider_solitaire/core",
    "spider_solitaire/app",
    "tower_of_hanoi/core",
    "tower_of_hanoi/app",
    "wine_glasses/core",
    "wine_glasses/app",
    "tripeaks/core",
    "tripeaks/app",
]
```

### Benefits

- **One `Cargo.lock`** at `rust/Cargo.lock` — single resolved version of every common dependency.
- **One `target/` directory** at `rust/target/` — shared build artifacts across all member crates.
- **Faster CI** — no redundant downloads / compiles.
- **Shared dependencies** via `[workspace.dependencies]`:
  ```toml
  [workspace.dependencies]
  ggez = "0.10.0"
  resvg = "0.41.0"
  image = "0.25"
  ```
  Member crates reference them with `ggez.workspace = true` so version bumps happen in one place.

### Out of Scope (Deliberate)

- **`rust/tetris`** and **`rust/openrouter_chat`** still use `ggez 0.9.x` and keep their own workspaces — a workspace cannot share artifacts across major versions anyway.
- Every other project under `rust/` keeps its own workspace (or none) and is listed in `exclude` so this workspace root does not claim it. `golf_kids` keeps its own workspace too (it depends on `golf_core` by path, which Cargo resolves across workspaces).

## Usage

Run from the **repository root** with the shared workspace manifest:

```bash
# Run a ggez app
cargo run --manifest-path rust/Cargo.toml -p checkers_app

# Test a core crate
cargo test --manifest-path rust/Cargo.toml -p golf_core

# Check formatting across the whole workspace
cargo fmt --all --manifest-path rust/Cargo.toml -- --check

# Lint across the whole workspace
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings

# Test everything
cargo test --manifest-path rust/Cargo.toml --workspace
```

## References

- `rust/Cargo.toml` — the workspace manifest itself
- `build-scripts/README.MD` — Docker build environment that uses this workspace
- `docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD` — linting and testing plan for the workspace
