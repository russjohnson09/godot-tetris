# Rust Style Guidelines & Best Practices

This document is the central style guide and best-practices reference for all Rust code in this monorepo. It supplements per-crate `AGENTS.md` files and the shared workflow guidance in the root `AGENTS.MD`.

> **Scope:** every crate under `rust/`, including core game logic, ggez/egui front-ends, the Godot 3 GDNative crate under `godot/board_games_godot3/rust`, and standalone tools.

## 1. Toolchain

The repository targets the **stable** Rust toolchain with `clippy` and `rustfmt` installed:

```toml
# rust/rust-toolchain.toml
[toolchain]
channel = "stable"
components = ["clippy", "rustfmt"]
```

Install the toolchain once, then run checks from the repository root:

```bash
cargo fmt --all -- --check   # formatting
cargo clippy --all-targets -- -D warnings   # linting
cargo test --workspace       # testing
```

Run `cargo test`/`cargo check` from the repository root using `--manifest-path`.
Every project is its own workspace rooted at `rust/<project>/Cargo.toml`
(the old shared `rust/Cargo.toml` has been removed):

```bash
cargo check --manifest-path rust/<project>/Cargo.toml -p <crate>
cargo test  --manifest-path rust/<project>/Cargo.toml -p <crate>
```

Some crates pin their own toolchain (e.g. `gba_rust` uses nightly + `rust-src`). Keep those overrides minimal and intentional.

## 2. Formatting (`rustfmt`)

Run `cargo fmt --all -- --check` on every change; CI fails on unformatted code.

- Use **4 spaces**, no tabs — except `ggegui`, which carries a local `rustfmt.toml` with `hard_tabs = true` (kept only because that crate predates the global rule).
- Do not add `rustfmt.toml` files project-wide without a clear reason; the global default formatting is the repo standard.
- Format before committing, not after review catches it.

## 3. Linting (`clippy`)

Every workspace enables clippy with warnings promoted to errors. Each
workspace root declares the lint set once in its `[workspace.lints]`
table — each `rust/<project>/Cargo.toml` declares its own copy; member
crates opt in with `[lints] workspace = true`:

```toml
# <workspace-root>/Cargo.toml — shared by that workspace's members
[workspace.lints.rust]
unsafe_code = "warn"

[workspace.lints.clippy]
all = "warn"
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

Every workspace under `rust/` (there is no shared root manifest
anymore) declares the same `[workspace.lints]` block in its own root
`Cargo.toml`. The klondike crates go further with `deny` in per-crate
`[lints.clippy]` tables.

`clippy.toml` files carve out exceptions for **tests only**:

```toml
# e.g. rust/clippy.toml (ggez workspace) or rust/tetris/clippy.toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
```

Rules:
- `all = "warn"` minimum; Tier A crates (core game logic) may additionally enable `pedantic`.
- Treat `unwrap_used`, `expect_used`, and `panic` as warnings in production code — with `-D warnings` in CI they are hard errors.
- The `allow-*-in-tests` flags only exempt `#[test]` functions and `#[cfg(test)]` code. Helper functions in `tests/` files that are not `#[test]` are still linted — return `Option`/`Result` and unwrap at the call site, or use `assert!`.
- Never silence warnings with `#[allow(...)]` on production code — fix the root cause instead (see root `AGENTS.MD`, step 7).
- `unsafe` is `warn`; avoid it outside Godot GDNative boilerplate (`init`/`register_with`) where `gdnative` requires it.
- Add new clippy lints only with a `clippy.toml` exception justified in a comment.
- See `docs/technical/CLIPPY_TOML.MD` for the full clippy.toml reference.

## 4. Error handling

- Propagate errors with `Result` and `?`. Avoid `.unwrap()` / `.expect()` / `.panic!()` in production code.
- Tests may use `.unwrap()`/`.expect()` inside `#[test]` functions and `#[cfg(test)]` modules (covered by the test `clippy.toml` exceptions), but prefer `expect` with a message where the failure mode matters. Non-`#[test]` helpers in `tests/` files are linted normally — see §3.
- Preserve existing error types and public signatures unless explicitly asked to change them.
- For fallible Godot bindings / FFI, return `Result` across the Rust boundary and translate to Godot-compatible types at the edge.

## 5. Code style

| Topic | Guideline |
|-------|-----------|
| **Imports** | Group std, then external crates, then self/`crate`; alphabetize within groups. Use `crate::` paths for internal modules. |
| **Naming** | `PascalCase` for types/traits/enums/variants; `snake_case` for functions/variables/modules/files; `SCREAMING_SNAKE_CASE` for constants. |
| **Doc comments** | Every `pub` item gets `///` docs. Crate roots get `//!` module docs describing purpose and public API surface. |
| **Tests** | Unit tests live next to code (`#[cfg(test)] mod tests`). Integration tests go in `tests/`. Name tests descriptively (`test_<behavior>_<expected>`). Add a `// BUG NOTE:` comment above a test that encodes a known discrepancy. |
| **`unsafe`** | Avoid. If required (godot-rust boilerplate, FFI), isolate it in a small module with a safety comment and a `#[allow(unsafe_code)]` at the module level only. |
| **Dependencies** | Do not add new `Cargo.toml` dependencies without an explicit request. Prefer reusing existing workspace deps; see `docs/REDUCE_DUPLICATE_DEPS.MD`. Licenses must be permissive — see below. |

### Dependency licenses

This repo's games ship as binaries (ggez apps, Godot GDNative libs), so
dependency licenses are a shipping concern, not just a code concern.

- **Permissive licenses only:** MIT, Apache-2.0, BSD-2/3-Clause,
  ISC, Zlib, Unicode-3.0, CC0-1.0. All are fine for commercial use.
- **Avoid for shipped code:** GPL/AGPL/LGPL (copyleft — GPL would force
  the whole binary open; AGPL reaches over a network), SSPL, BUSL,
  Commons Clause, "free for non-commercial use", or anything without
  an explicit license file (unlicensed = all rights reserved).
- **Dual-licensed crates** (e.g. `Apache-2.0 OR MIT`) are fine —
  pick the more convenient arm, and keep the license text in the
  crate's source for attribution.
- **Check the whole tree, not just the direct dep.** `cargo tree`
  shows the resolved graph; `cargo-deny` (`cargo deny check licenses`)
  or `cargo about` can audit it. A permissive direct dep can pull in
  a copyleft transitive dep.
- **Vendored / git deps** need the same check — look at the license
  in the source, not the crates.io metadata (which is sometimes wrong
  or missing for git deps).
- **Assets are separate** — this section covers Rust crates only;
  images/audio/fonts follow the provenance rules in `AGENTS.MD` and
  `docs/FREE_SOUNDS_AND_IMAGES.MD`.
- **When in doubt, don't add it.** Ask the maintainer or implement the
  small piece in `core/` instead.

Verified permissive examples (Dec 2026): `lonelybot` (MIT),
`sigoden/klondike` (MIT), `dealbreaker` (Apache-2.0 OR MIT),
`ShootMe/Klondike-Solver` / `MinimalKlondike` (MIT).

### Readability

The repo-wide standard in root `AGENTS.MD` ("Readability") applies here too.
Rust-specific notes:

- Prefer a plain `for`/`if` over a dense iterator chain when the chain hides
  the data flow; a short `.map()`/`.filter()` is fine, a five-stage
  `.flat_map().fold().collect()` puzzle is not.
- Use `let` bindings to name intermediate values instead of nesting calls:
  `let cleared = board.clear_lines();` then use `cleared` — don't repeat a
  complex expression to avoid a variable.
- Match on enums instead of chaining `if x == Variant::A` comparisons when
  the set of cases is known; keep `match` arms small enough to read at a
  glance.
- `impl` blocks and `pub fn` signatures are part of the readable surface —
  group related methods, and don't expose helpers that exist only to make a
  call site shorter.
- When a `#[cfg(test)]` helper grows complex, that's a sign the production
  function wants splitting, not that the test needs cleverness.

## 6. Workspace structure

Every game follows the **core + front-end split**:

- `core/` — display-independent Rust logic (rules, state, events). No GUI/audio deps where practical.
- `app/` — optional ggez standalone front end.
- `godot/board_games_godot3/rust` — the Godot 3 GDNative (`cdylib`) over the board-game cores (one module per game).
- `gui/` / `tui/` — optional egui or terminal front ends.

Members are declared in a root `Cargo.toml` per project; excluded crates (extension cdylibs, Android builds, bare-metal GBA) keep their own workspace or none, listed in `exclude`.

Run commands from the **repository root**:

```bash
cargo run  --manifest-path rust/<project>/Cargo.toml -p <crate>
cargo test --manifest-path rust/<project>/Cargo.toml -p <crate>
cargo check --manifest-path rust/<project>/Cargo.toml --tests
```

## 7. Verification before committing

1. `cargo fmt --all -- --check` — formatting clean
2. `cargo clippy --all-targets -- -D warnings` — no warnings
3. `cargo test --workspace` — all tests pass (run per relevant workspace)
4. Fix root causes of compiler errors; do not silence with `#[allow(...)]`
5. Commit all changes made during the session (root `AGENTS.MD` git hygiene)

## 8. References

- Root `AGENTS.MD` — monorepo-wide workflow, git hygiene, OpenCode/OpenRouter integration
- Per-crate `AGENTS.md` (e.g. `rust/tetris/AGENTS.md`, `rust/othello/AGENTS.md`) — crate-specific rules
- `rust/tetris/AUDIT.md` — tetris lint status, tier recommendations, missing-docs plan
- `scripts/check.sh` — local mirror of the CI gate (fmt + clippy + tests)
- `build-scripts/README.MD` — Docker build environment versions (Rust/Godot/Android SDK/NDK)
- `docs/REDUCE_DUPLICATE_DEPS.MD` — shared-dependency workspace strategy
