# Rust overview

How this monorepo uses Rust: the workspace layout, the core +
front-end pattern every game follows, and the toolchain/lint setup.
For style rules see
[RUST_STYLE_GUIDE.MD](https://github.com/russjohnson09/godot-tetris/blob/dev/docs/RUST_STYLE_GUIDE.MD);
for agent/human orientation see
[AGENTS.MD](https://github.com/russjohnson09/godot-tetris/blob/dev/AGENTS.MD).

## One workspace per project

`rust/` holds over 45 independent Cargo workspaces — there is **no**
shared `rust/Cargo.toml`. Every project roots its own workspace at
`rust/<name>/Cargo.toml` with its own `Cargo.lock`, `target/`
directory, and `[workspace.lints]` table:

```
rust/<name>/
  Cargo.toml        # [workspace] root
  core/             # game logic / state (rules, events)
  app/              # optional ggez GUI / binary entry point
  <name>_godot/     # optional Godot 4 GDExtension
```

The workspaces were split on purpose so each project's dependency tree
resolves independently; see
[REDUCE_DUPLICATE_DEPS.MD](https://github.com/russjohnson09/godot-tetris/blob/dev/docs/REDUCE_DUPLICATE_DEPS.MD).
Side effect: ~48 `target/` directories can exceed 100 GB — reclaim
with `./build-scripts/cargo-clean-all.sh` (`--dry-run` previews sizes).

A few `*_godot` crates are deliberately **excluded** from the game
workspace and form their own workspace (e.g. `rust/chess/chess_godot`),
while others are workspace members (e.g. `tetris_godot`). Always check
the nearest `Cargo.toml` for which workspace a crate belongs to before
running cargo — the manifest path decides it.

## Core + front-end pattern

Every game separates rules from rendering:

- **`core/`** — a display-independent crate owning rules, state, and
  event handling. Kept deterministic (seeded RNG, no wall-clock or
  global state) so it can be unit-tested headlessly.
- **Front-end** — one of:
  - a **ggez** standalone app in `app/` (tetris, klondike, chess,
    othello, scrabble, …);
  - a **Godot 4 GDExtension** in a sibling `*_godot/` crate
    (tetris_godot, chess_godot, othello_godot, …), loaded by a project
    under `godot/` — see [Rust Godot extensions](Rust-Godot-Extensions);
  - an **egui/eframe** GUI — per-project `gui/` crates, aggregated by
    the `rust/egui_apps` virtual workspace;
  - a **terminal/TUI** UI (microphone `ui`, tts_wrapper, golf_kids);
  - a **wasm FFI** wrapper (checkers `web/` → `checkers_web`, driving
    the static front-end under `html/`).

## Toolchain

`rust/rust-toolchain.toml` pins `channel = "stable"` with the `clippy`
and `rustfmt` components — running cargo anywhere inside `rust/` picks
it up automatically. Individual projects may add their own
`rust-toolchain.toml` overrides.

## Lints

Each workspace root declares `[workspace.lints]`:
`unsafe_code`, `clippy::all`, `clippy::unwrap_used`,
`clippy::expect_used`, and `clippy::panic` (all `warn`); member crates
opt in with `[lints] workspace = true`. `rust/clippy.toml` allows
unwrap/expect/panic only inside `#[test]`/`#[cfg(test)]` code —
non-test helpers in `tests/` files are still linted. See
[CLIPPY_TOML.MD](https://github.com/russjohnson09/godot-tetris/blob/dev/docs/technical/CLIPPY_TOML.MD).

Error handling convention: propagate with `Result` and `?`; avoid
`.unwrap()`/`unsafe` outside tests.

## More repo docs

- [RUST_STYLE_GUIDE.MD](https://github.com/russjohnson09/godot-tetris/blob/dev/docs/RUST_STYLE_GUIDE.MD) — house Rust style
- [REDUCE_DUPLICATE_DEPS.MD](https://github.com/russjohnson09/godot-tetris/blob/dev/docs/REDUCE_DUPLICATE_DEPS.MD) — why the workspaces are split
- [RUST_TESTS_AND_SCCACHE.MD](https://github.com/russjohnson09/godot-tetris/blob/dev/docs/technical/RUST_TESTS_AND_SCCACHE.MD) — test layout and CI caching
- [Quality attributes](https://github.com/russjohnson09/godot-tetris/blob/dev/docs/technical/quality/QUALITY_ATTRIBUTES.MD) — arc42-based quality model for new code
