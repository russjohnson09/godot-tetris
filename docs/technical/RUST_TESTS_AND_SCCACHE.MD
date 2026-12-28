# Rust tests, clippy, and sccache

How `scripts/run-rust-tests-and-lint.sh` works, why a full `--clean` run is
expensive, and how `sccache` makes it affordable.

## What the script does

`scripts/run-rust-tests-and-lint.sh` runs `cargo test --workspace` and
`cargo clippy --workspace -- -D warnings` across every Rust workspace in
`rust/` — every game/tool is its own workspace rooted at
`rust/<game>/Cargo.toml` (the old shared `rust/Cargo.toml` ggez
workspace has been fully split; see `docs/REDUCE_DUPLICATE_DEPS.MD` for
why they are split). `rust/egui_apps` also covers `sqlite_chat`'s
former workspace.

The concrete manifest list lives in the script's `standalone_manifests`
array and is maintained by hand — keep it in sync when workspaces are
added or removed. (`gba_rust` is special-cased: bare-metal
`thumbv4t-none-eabi` target, so it gets clippy only, no host-runnable
tests.)

The Godot 3 GDNative crates live outside `rust/` under
`godot/board_games_godot3/rust`; pass `--godot-extensions` to test/lint
only those, built with `--no-default-features` so the vendored
GDNative API JSON is used and no Godot 3 binary is needed.

Workspaces run **serially**, one after another. Each is entered via
`cd` first so its own `.cargo/config.toml` and `rust-toolchain.toml`
are honored (cargo discovers both by walking up from the CWD).

## Why `--clean` is slow

Each workspace has its own `target/` directory (~30 of them, ~100 GB
total — see `docs/REDUCE_DUPLICATE_DEPS.MD`). `--clean` runs
`cargo clean --workspace` in each one before building, so every shared
dependency (`serde`, `ggez`, `godot`, `tokio`, …) is compiled from
scratch once **per workspace**. Without `--clean`, cargo reuses existing
`target/` artifacts and only rebuilds what changed — which is what you
want for routine local runs. Reserve `--clean` for toolchain or
dependency changes, or to reproduce a CI-like from-scratch build.

## sccache

`sccache` is a compiler cache that wraps `rustc` (`RUSTC_WRAPPER`). It
stores compiled artifacts in a content-addressed cache keyed by rustc
version, flags, and inputs, so identical dependency builds are reused:

- **across workspaces** — `serde`/`godot`/etc. compile once total instead
  of ~30 times,
- **across `cargo clean`** — the cache lives outside `target/`, so
  `--clean` no longer forces dependency rebuilds,
- **across runs and machines** — CI uploads it to the GitHub Actions
  cache backend.

### Local usage

The script auto-detects sccache: if it is on `PATH` and `RUSTC_WRAPPER`
is not already set, the script exports `RUSTC_WRAPPER=sccache` for all
cargo invocations. If you have a different wrapper configured, it is
respected.

```bash
# One-time install (compiles from source; or use scoop/choco/winget):
./scripts/run-rust-tests-and-lint.sh --install-sccache
# or: cargo install sccache --locked

# From then on:
./scripts/run-rust-tests-and-lint.sh --clean
```

To set it up manually instead of via the flag:

```bash
export RUSTC_WRAPPER=sccache
```

### Refreshing lockfiles

`--update-locks` runs `cargo update` in every workspace before testing,
rewriting each `Cargo.lock` to the newest semver-compatible versions.
Useful for picking up shared dependency releases across the ~30
workspaces at once (stale locks are why e.g. `egui`/`eframe` had drifted
to `0.38.0` in some workspaces while others had `0.38.1`). It modifies
lockfiles, so review the diff afterwards — and note it can pull in
releases published very recently. It composes with the other flags:

```bash
./scripts/run-rust-tests-and-lint.sh --update-locks --clean
```

### Cache size and location

Default cap is **10 GiB** with LRU eviction — a ceiling, not a fixed
allocation. On Windows it lives at
`%LOCALAPPDATA%\Mozilla\sccache`; on Linux `~/.cache/sccache`; on macOS
`~/Library/Caches/Mozilla.sccache`.

Relevant environment variables:

- `SCCACHE_CACHE_SIZE` — max size, e.g. `SCCACHE_CACHE_SIZE="20G"`
  (`K`/`M`/`G`/`T` suffixes; `20GB` is rejected, use `20G`).
- `SCCACHE_DIR` — relocate the cache directory.
- `SCCACHE_GHA_ENABLED=true` — use the GitHub Actions cache backend
  (set by CI, see below).

Only one local sccache server may use a given cache dir at a time;
concurrent servers race and cause spurious build failures.

### What sccache does not cache

Build scripts and proc-macro execution run normally, and a few rustc
invocation types fall back to direct compilation. Expect a large but not
literal 30× speedup on `--clean` — dependency codegen is the dominant
cost and mostly *is* cached. The first `--clean` run after installing
still pays full compile cost to populate the cache.

## CI

`.github/workflows/rust-checks.yml` (the `Rust tests and clippy` job, which
gates merges to `main` and `dev`) already uses sccache:

```yaml
env:
  SCCACHE_GHA_ENABLED: "true"
  RUSTC_WRAPPER: "sccache"
```

with `mozilla-actions/sccache-action` providing the binary. (The job
inlines its cargo commands; `run-rust-tests-and-lint.sh` is the local
equivalent and auto-detects sccache the same way.) The job deliberately does **not** use
`Swatinem/rust-cache` for `target/` — caching ~30 target directories was
the fragile part; sccache covers the expensive compilations instead (see
the comment in `rust-checks.yml` and `docs/REDUCE_DUPLICATE_DEPS.MD`).

## Related

- `docs/REDUCE_DUPLICATE_DEPS.MD` — why each workspace has its own
  `target/`, and the (currently rejected) shared-target-dir option.
- `build-scripts/cargo-clean-all.sh` — reclaims the ~100 GB of
  per-workspace `target/` dirs when disk gets tight. Does not touch the
  sccache cache.
- `scripts/run-rust-tests-and-lint.sh` — the script itself; `--help`
  prints the same usage block as this doc's summary.
