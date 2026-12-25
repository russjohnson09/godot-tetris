# Rust build & test

Commands and CI for the Rust workspaces under `rust/`.

## Per-project commands

Run cargo from the repo root against the project's **workspace root
manifest** (`rust/<name>/Cargo.toml`) — that decides which workspace a
crate belongs to:

```bash
# Whole workspace
cargo test  --manifest-path rust/<project>/Cargo.toml --workspace
cargo check --manifest-path rust/<project>/Cargo.toml --tests

# Single crate
cargo test --manifest-path rust/<project>/Cargo.toml -p <crate>

# Lint (the PR gate requires a clean run)
cargo clippy --manifest-path rust/<project>/Cargo.toml --all-targets -- -D warnings
```

Rebuild a Godot extension's cdylib after touching it or any of its
dependencies:

```bash
cargo build --manifest-path rust/<game>/<name>_godot/Cargo.toml
```

## Layout reminders

- Over 45 workspaces → pass `--manifest-path` per project; there is no
  shared `rust/Cargo.toml`.
- Some `*_godot` crates are their own workspace even though they sit
  inside a game dir (e.g. `rust/chess/chess_godot`) — use the nearest
  `Cargo.toml`.
- `rust-toolchain.toml` pins stable + clippy + rustfmt.
- `rust/clippy.toml` permits unwrap/expect/panic in `#[test]` code
  only.

## Bulk builds & disk usage

- `rust/build-all.sh` builds every workspace serially (slow; CI uses a
  shared `CARGO_TARGET_DIR` instead — see
  `.github/actions/build-gdextensions`).
- `rust/` workspaces can exceed 100 GB of `target/` output; reclaim
  with `./build-scripts/cargo-clean-all.sh` (`--dry-run` first).

## CI

- **`.github/workflows/rust-checks.yml`** — PR gate "Rust tests and
  clippy": `cargo test` + `cargo clippy -D warnings` over the same
  GDExtension spec list `.github/actions/build-gdextensions` builds.
  Docs-only PRs (only `*.md`/`*.MD`/`docs/**` changes) skip it via a
  paths filter. Uses `sccache` (`RUSTC_WRAPPER`) and `Swatinem/rust-cache`.
- **`godot-tests.yml`** — headless Godot tests (`godot --headless -s
  res://tests/test_*.gd`); loads the `*_godot` cdylibs, so Rust changes
  can affect it.
- Required checks are enforced by the `main`/`dev` rulesets in
  `github/rulesets/` — job `name:` values must match the ruleset's
  status-check contexts.

## Conventions worth knowing

- Errors: `Result` + `?`; no `.unwrap()`/`unsafe` outside tests.
- Cores are deterministic (seeded RNG, no wall-clock/global state).
- Asset changes must update the provenance docs (`docs/assets/`,
  per-project `ASSETS_USED.md` / `SOURCES.MD`) in the same change.
