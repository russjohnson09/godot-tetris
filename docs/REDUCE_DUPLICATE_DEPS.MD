# Reducing duplicate Rust dependencies and `target/` directories

This repo contains many independent Cargo projects under `rust/`. Each
one keeps its own `target/` directory, so the same dependencies
(`serde`, `anyhow`, `ggez`, `godot`, …) are compiled and stored once per
project. On a developer machine this accumulates to **~100 GB** of build
artifacts (observed Dec 2026: 29 workspaces, ~97.5 GiB of `target/`
directories).

All `target/` directories are gitignored and fully regenerable — they
are a disk-space problem, not a correctness problem.

## Why there are so many workspaces

`rust/Cargo.toml` is the shared **ggez workspace** (board-game `core`/`app`
crates). Its `exclude` array lists ~30 directories that are **standalone
workspaces** — each has its own `[workspace]` table, `Cargo.lock`, and
`target/`.

The split is deliberate: the Godot GDExtension crates (`*_godot`,
`firebase/auth_godot`, `platformer`, `othello`, `tetris`, …) build a
`cdylib` against the `godot` crate. Keeping them out of the ggez
workspace prevents the `godot` crate (and its Android cross-build
requirements) from being pulled into every ggez app's dependency graph.
See the comments in `rust/Cargo.toml`'s `exclude` array and
`rust/build-all.sh`'s `STANDALONE_DIRS` list.

## Implemented: per-game workspaces (Dec 2026)

The shared ggez workspace has been split per game. Each of
`canasta`, `chess`, `chinese_checkers`, `golf`, `klondike`, `mancala`,
`math_quiz`, `marbles`, `racing`, `peggle`, `pyramid`, `scrabble`,
`tower_of_hanoi`, `wine_glasses`, `spider_solitaire`, and `tripeaks`
now has its own `[workspace]` root at `rust/<game>/Cargo.toml` with its
own `Cargo.lock` and `target/`. `rust/Cargo.toml` remains as a smaller
shared workspace holding only `checkers/*` and `golf_kids` (checkers
still needs the shared `workspace.dependencies` entries for
`chat_firebase`/`webrtc_firebase`; `golf_kids` path-depends on
`golf/core` across the workspace boundary, which cargo allows).

Each new root carries the same `[workspace.lints]` block and only the
`[workspace.dependencies]` its members actually use (`ggez` everywhere,
plus `resvg`/`image` where needed). Nested `*_godot` crates keep their
own workspaces and are listed in the game root's `exclude`.

**Godot projects are unaffected**: every `godot/**/*.gdextension` file
points into a standalone extension workspace's own `target/` (e.g.
`rust/chess/chess_godot/target/...`), never into `rust/target/`. The
extensions consume the game cores purely through path dependencies,
which do not require the dependency to share a workspace — verified by
`cargo check` in `chess_godot`/`klondike_godot` after the split.

Tooling updated to match: `scripts/run-rust-tests-and-lint.sh`,
`scripts/check.sh`, `scripts/rust-coverage.sh`, and
`rust/build-all.sh`'s `STANDALONE_DIRS` all list the new workspace
roots. Note that `cargo test --manifest-path rust/Cargo.toml -p
<crate>` no longer resolves crates that moved to a game workspace —
use `rust/<game>/Cargo.toml` instead (see `docs/RUST_STYLE_GUIDE.MD`).

## Cleaning up build artifacts

`build-scripts/cargo-clean-all.sh` is the escape hatch. It finds every
`Cargo.toml` under `rust/`, resolves each one's workspace root and
target directory via `cargo metadata --offline --no-deps`, and runs
`cargo clean` **once per distinct workspace root** (member crates share
the root's `target/`).

```bash
build-scripts/cargo-clean-all.sh --dry-run   # list workspaces + sizes; delete nothing
build-scripts/cargo-clean-all.sh             # actually clean (~100 GB reclaimable)
build-scripts/cargo-clean-all.sh --dry-run path/to/other/tree   # scan a different tree
```

Workspaces without a `target/` directory are skipped; a failure on one
project does not stop the rest, and the script exits non-zero if
anything failed. See `build-scripts/README.MD` for details.

Run it periodically (or when disk gets tight) — there is no automated
cleanup; CI runners start from clean checkouts anyway.

## Implemented: `rust/egui_apps` workspace (Dec 2026)

The first consolidation predicted below has landed, scoped to the
eframe/egui front ends only. `rust/egui_apps/Cargo.toml` is a virtual
workspace whose members are the ~10 eframe/egui crates, most of which
live *outside* its directory tree — cargo supports this via
`workspace = "../egui_apps"` in each member's `[package]` table (the
member points at the root; the root lists `members = ["../..."]`). No
crates were moved and no path dependencies changed.

Members: the `gui/` crates of `chat_firebase`, `note_taker`, `loss`,
`microphone` (+ `a4_virtual_mic`), `p2p_chat`, `tts_wrapper`, plus the
whole-package apps `sqlite_chat`, `straycat_wrapper`, and
`voicebank_creator` (their own `[workspace]` tables were removed).

Effects:

- One shared `Cargo.lock` and `target/` for the whole eframe/wgpu/egui
  tree instead of ~10 copies; `cargo test --workspace` there covers all
  front ends (the test script lists `rust/egui_apps/Cargo.toml` once
  instead of the three converted apps).
- Parent workspaces keep their library members; their `Cargo.lock`s
  dropped the eframe/wgpu entries on next resolve.
- `cargo::missing_lints_inheritance` warnings are silenced with empty
  `[lints]` tables on packages that intentionally do not inherit the
  workspace lints (only the two microphone GUIs opt in via
  `[lints] workspace = true`).

The godot `*_godot` crates were deliberately left as separate
workspaces for now: merging them would move their `target/` dir and
break every `.gdextension` file's hard-coded `res://../../rust/<crate>/
target/...` path (plus the CI `build-gdextensions` action and Android
Docker paths). That migration is still available if wanted — see the
options below.

## Can the redundant `target/` directories be reduced?

The duplication is a direct consequence of the standalone-workspace
split. Options, roughly in order of invasiveness:

### 1. Status quo + periodic `cargo-clean-all.sh` (current approach)

Zero risk, zero code changes. Cost: every `cargo build`/`test` in each
workspace recompiles shared deps into its own `target/`, and disk usage
regrows until cleaned. This is what the repo does today.

### 2. Shared `target/` directory via `build.target-dir`

A single `rust/.cargo/config.toml` with:

```toml
[build]
target-dir = "target"   # resolves to rust/target for every workspace under rust/
```

would make **all** workspaces share `rust/target`, so common
dependencies are compiled once instead of ~30 times. Cargo fingerprints
artifacts per feature-set/profile, so different workspaces coexist
safely in one directory.

**Blockers / costs — this is why it is not enabled:**

- **`.gdextension` paths are hard-coded per project.** Every
  `godot/**/*.gdextension` file points at
  `res://../../rust/<project>/target/<profile>/lib<name>.so|dll`
  (e.g. `godot/othello/OthelloGodot.gdextension` →
  `rust/othello/target/debug/libothello_godot.so`). Switching to a
  shared target dir requires updating every `.gdextension` file to
  `res://../../rust/target/...`. Library file names are unique per
  crate, so the shared `debug/`/`release/` dirs can host them all — but
  every file must be found and edited.
- **`cargo clean` becomes a footgun.** `cargo clean` in *any* workspace
  removes the entire shared `target/` directory, wiping artifacts for
  all ~30 projects. `cargo-clean-all.sh` would also collapse to a
  single clean.
- **`rust/build-all.sh --android`** sets per-crate `CARGO_TARGET_DIR`
  overrides for crates whose `.gdextension` paths expect a specific
  layout (see the `secure_password_store` comment); those expectations
  would need re-checking.
- Workflows under `.github/workflows/` may reference per-project
  `target/` paths for artifact upload; they would need auditing.

If adopted, do it as a dedicated change: add the config, update all
`.gdextension` files, audit `build-all.sh` and workflows, and document
the new `cargo clean` semantics.

The Rust CI jobs use `sccache` with the GitHub Actions cache backend
(`SCCACHE_GHA_ENABLED=true` + `RUSTC_WRAPPER=sccache`), so `cargo` still
runs every build while unchanged dependency compilations are reused
across the standalone workspaces and between runs. The `Rust tests and
clippy` job also sets `cache-targets: false` on `rust-cache` for the
same reason: caching ~30 `target/` directories was the fragile part.

### 3. Consolidate the standalone workspaces into fewer workspaces

Rejected. Merging e.g. all `*_godot` crates into one workspace would
still duplicate the `godot` crate's deps across unrelated crates, and
merging them into the ggez workspace is exactly what the `exclude`
split exists to prevent (see above).

### 4. Compiler caches (sccache, shared CARGO_HOME registry)

`CARGO_HOME` (the registry cache in `~/.cargo`) is already shared across
workspaces — only `target/` is duplicated. `sccache` shares *compiled
artifact* caches across workspaces and machines; the Rust CI jobs now
use it (see above), which reduces rebuild time but does not shrink
`target/` itself. See `docs/technical/RUST_TESTS_AND_SCCACHE.MD` for how
the test script wires it up locally and in CI.

## Known hazard: `gpu-allocator` vs `windows` crate versions (Windows only)

`wgpu-hal` (via `ggez` or `eframe`) and its `gpu-allocator` dependency
must agree on the `windows` crate major version for the D3D12 backend.
`gpu-allocator` accepts `windows >=0.53, <=0.62`, so cargo's resolver
sometimes pins it to an older `windows` (0.54/0.58) pulled in by another
dep (`tts` in `tts_wrapper`, `glutin` in `tetris`, etc.) while `wgpu-hal`
requires 0.62 — `cargo check` then fails inside `wgpu-hal`'s dx12 code
with "multiple different versions of crate `windows`" errors. This only
reproduces on Windows; Linux CI never compiles the dx12 backend.

If you hit it, fix the `gpu-allocator` entry's `"windows X.Y.Z"` edge in
the workspace `Cargo.lock` to `"windows 0.62.2"` (a version already in
that lock) and re-run `cargo check`. Note that a later `cargo update`
may re-resolve the edge back to the older version and reintroduce the
breakage — check the edge again after dependency updates.

## Recommendation

Keep the per-workspace `target/` layout (the `.gdextension` path
coupling makes option 2 a real migration, not a config tweak) and run
`build-scripts/cargo-clean-all.sh` when disk usage grows. If the ~100 GB
recurrence becomes annoying, option 2 is the only change that actually
eliminates the duplication rather than periodically deleting it.
