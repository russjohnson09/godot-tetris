# Reducing duplicate Rust dependencies and `target/` directories

> **Status update:** the Rust prototypes were retired to `archive/rust/`
> — `rust/` now holds only the `godot/board_games` GDExtension crates,
> their `core`/`network` dependencies, the shared
> `chat_firebase`/`webrtc_firebase`/`p2p_transport`/
> `secure_password_store` support crates, and `script-tools` (14
> workspaces). Sections below describing the ggez games and
> `rust/egui_apps` are historical; the analysis still applies to the
> remaining workspaces.

This repo contains many independent Cargo projects under `rust/`. Each
one keeps its own `target/` directory, so the same dependencies
(`serde`, `anyhow`, `ggez`, `godot`, …) are compiled and stored once per
project. On a developer machine this accumulates to **~100 GB** of build
artifacts (observed Dec 2026: 29 workspaces, ~97.5 GiB of `target/`
directories).

All `target/` directories are gitignored and fully regenerable — they
are a disk-space problem, not a correctness problem.

## Why there are so many workspaces

There is **no shared `rust/Cargo.toml` anymore** — it was fully split
in Dec 2026. Every project under `rust/` is its own workspace with its
own `[workspace]` table, `Cargo.lock`, and `target/` (~40 workspaces
total). The ggez game crates that used to share one workspace
(`canasta`, `chess`, `checkers`, `chinese_checkers`, `golf`,
`klondike`, `mancala`, `math_quiz`, `marbles`, `peggle`, `pyramid`,
`racing`, `scrabble`, `spider_solitaire`, `tower_of_hanoi`,
`tripeaks`, `wine_glasses`, `golf_kids`) each got a root
`Cargo.toml` at `rust/<game>/` carrying the same `[workspace.lints]`
block and only the `[workspace.dependencies]` their members use.

The Godot GDExtension crates (`*_godot`, `firebase/auth_godot`,
`platformer`, `othello`, `tetris`, …) remain separate workspaces that
path-depend on the game `core` crates — path deps do not require the
dependency to share a workspace, so the split did not touch them (see
the per-game `exclude` lists, e.g. `rust/chess/Cargo.toml` excludes
`chess_godot`). Keeping the cdylibs out of the ggez crates' workspaces
still prevents the `godot` crate (and its Android cross-build
requirements) from entering their dependency graphs.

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

## Implemented: `rust/egui_apps` workspace (Dec 2026) — since archived

> `rust/egui_apps` and all of its member crates were retired to
> `archive/rust/`; kept here for the historical record.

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
