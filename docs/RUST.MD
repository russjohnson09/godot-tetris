# Rust

How the Rust programming language works, when it was introduced, and
how this monorepo uses it. For coding conventions see
`docs/RUST_STYLE_GUIDE.MD`; for the workspace layout rationale see
`docs/REDUCE_DUPLICATE_DEPS.MD`.

## The language

Rust is a compiled, statically-typed systems programming language. Its
defining feature is **ownership**: every value has exactly one owner,
and the compiler's **borrow checker** verifies that references can never
outlive or mutably alias the data they point to. That gives memory
safety — no use-after-free, no data races in safe code — **without a
garbage collector**, which is what makes Rust practical for game logic,
FFI libraries, and bare-metal targets alike.

Pieces used throughout this repo:

- **`cargo`** — the build tool and package manager. Builds, tests,
  `clippy` linting, `rustfmt` formatting, and dependency resolution all
  go through it.
- **Crates** — compilation units. Library crates produce `rlib`s for
  other Rust code, or `cdylib`s (`.so`/`.dll`) for FFI — which is how
  the Godot GDExtensions are built.
- **Workspaces** — a `Cargo.toml` with `[workspace]` groups related
  crates under one `Cargo.lock`, one `target/` directory, and shared
  `[workspace.lints]` / `[workspace.dependencies]` tables.
- **`Result` + `?`** — explicit error propagation; this repo's lint
  set warns on `.unwrap()`/`.expect()`/`panic!` outside tests.
- **`unsafe`** — fenced-off blocks for the rare places the checker
  can't verify (e.g. godot-rust's `ExtensionLibrary` entry point).

### When it was introduced

- **2006** — started as Graydon Hoare's personal project.
- **2009** — Mozilla began sponsoring development; the first public
  announcements and releases followed in 2010.
- **2015-05-15** — **Rust 1.0** released, starting the stability
  guarantee that stable releases never break existing code.
- **Editions** — 2015, 2018, 2021, and 2024 bundle backwards-compatible
  surface changes. Crates here use editions 2021 and 2024.
- **2021** — the Rust Foundation was formed to steward the project.

## Rust in this repository

`rust/` holds **~40 independent Cargo workspaces** — one per project,
each rooted at `rust/<name>/Cargo.toml` with its own `Cargo.lock`,
`target/`, and `[workspace.lints]` block. There is no shared
`rust/Cargo.toml` anymore (see the timeline below).

### Core + front-end pattern

Every game follows the same split:

- **`core/` (or `*_core`)** — display-independent crate owning the
  rules, state, and events. Deterministic where practical (seeded RNG,
  no wall-clock/global state).
- **A front-end**, one of:
  - **ggez** standalone app (`app/`) — e.g. `tetris`, `klondike_app`;
  - **Godot 4 GDExtension** (`*_godot/`) — e.g. `tetris_godot`,
    `othello_godot`;
  - **egui** GUI (`gui/`) — consolidated into the `rust/egui_apps`
    virtual workspace;
  - **terminal/TUI** — e.g. `microphone`, `tts_wrapper`;
  - **WebAssembly** — `rust/checkers/web` compiles `checkers_core` to
    wasm for the dependency-free static page in `html/`.

The same `core` can drive several front-ends at once: `tetris_core`
backs both the ggez game and the Godot port, and `checkers_core` runs
in the ggez app, the Godot extension, and the browser.

### Godot GDExtensions

The `*_godot` crates are `cdylib`s built on
[godot-rust](https://github.com/godot-rust/gdext) (`godot = "0.5.6"`).
Classes annotated `#[class]` + `#[godot_api]` register with the engine
and `#[func]`s become callable from GDScript.

Each Godot project's `.gdextension` file declares
`entry_symbol = "gdext_rust_init"` and maps the cdylib per OS/profile —
e.g. `godot/tetris/TetrisGodot.gdextension` points at
`res://../../rust/tetris/target/debug/libtetris_godot.so`. The paths
resolve from the project root, and the library lands in the
*workspace* `target/` dir: `rust/tetris/target/` because `tetris_godot`
is a workspace member, `rust/checkers/checkers_godot/target/` where the
extension is its own workspace root. The editor loads the library
straight out of `target/`, so `cargo check`/`test`/`clippy` do **not**
update what the editor runs — rebuild after any change to the
extension or its dependencies:

```bash
cargo build --manifest-path rust/<game>/<name>_godot/Cargo.toml
```

`features = ["register-docs"]` on the `godot` dependency embeds `///`
doc comments into the DLL so they show up in the editor's API docs.

### Toolchain, lints, tests

- `rust/rust-toolchain.toml` pins **stable** + `clippy` + `rustfmt`
  (cargo discovers it walking up from `rust/`). `gba_rust` pins nightly
  + `rust-src` for its bare-metal target.
- Each workspace root declares `[workspace.lints]` (`unsafe_code`,
  `clippy::all`, `unwrap_used`, `expect_used`, `panic`); members opt in
  with `[lints] workspace = true`. `rust/clippy.toml` relaxes
  unwrap/expect/panic inside `#[test]` code only — see
  `docs/technical/CLIPPY_TOML.MD`.
- Run checks per workspace from the repo root:

  ```bash
  cargo test   --manifest-path rust/<project>/Cargo.toml --workspace
  cargo clippy --manifest-path rust/<project>/Cargo.toml --all-targets -- -D warnings
  ```

- `scripts/run-rust-tests-and-lint.sh` iterates every workspace and
  auto-uses `sccache` when available; CI does the same with the GitHub
  Actions cache backend (`docs/technical/RUST_TESTS_AND_SCCACHE.MD`).
- `docs/rustlib/<crate>_core.txt` holds generated public-API listings
  of the core crates for quick review.
- Per-workspace `target/` dirs add up (~100 GB); reclaim with
  `build-scripts/cargo-clean-all.sh`.

## When Rust was introduced to this repo

Rust has been here since **day one** — the repository was created on
**2026-12-03** and the first commit already contained
`rust/tetromino_sheet`, a small tool that renders the tetromino sprite
sheet. The same day the `rust/tetris/` workspace took shape with
`tetris_core`, the ggez `app`, and `tetris_godot` — the first Godot
GDExtension — next to the `godot/tetris` project. The core +
front-end pattern was set from the start.

| Date | Milestone |
|---|---|
| 2026-12-03 | Repo created. `tetromino_sheet` in the first commit; `tetris_events` prototype reorganized into `rust/tetris/` (`tetris_core` + `app` + `tetris_godot`) plus the first Godot project. |
| 2026-12-05 | `math_misc` helper crate and the sine-wave experiments that became `soundboard`. |
| 2026-12-08–09 | Othello; `openrouter_chat`. |
| 2026-12-11 | Mancala, checkers, klondike, `soundboard`. |
| 2026-12-13 | Golf, TriPeaks, Scrabble, chess, Chinese checkers, pyramid — most of the card/board family in one pass. |
| 2026-12-14 | `speech_synthesis`, `webrtc_firebase`, Firebase chat/auth crates. The shared `rust/Cargo.toml` ggez workspace was created to group the growing game family. |
| 2026-12-16–20 | `math_quiz`; `klondike_godot` extension; spider solitaire. |
| 2026-12-24 | Shared `rust/Cargo.toml` removed — every project became its own workspace (~40 roots). `rust/egui_apps` virtual workspace consolidates the eframe/egui front ends. |

The `*_godot` cdylib crates were kept as separate workspaces even while
the shared workspace existed — path dependencies let them reuse the
core crates without pulling the `godot` crate (and its Android
cross-build requirements) into the ggez dependency graphs.

## References

- `AGENTS.MD` — monorepo structure, workflow, rebuilding extensions
- `docs/RUST_STYLE_GUIDE.MD` — style guide and best practices
- `docs/REDUCE_DUPLICATE_DEPS.MD` — workspace split history and
  `target/` disk usage
- `docs/technical/RUST_TESTS_AND_SCCACHE.MD` — test script and caching
- `docs/technical/CLIPPY_TOML.MD` — clippy.toml test carve-outs
