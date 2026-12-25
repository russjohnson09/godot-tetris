# clippy.toml

Clippy configuration files that relax the `unwrap_used` / `expect_used` /
`panic` lints inside test code only.

## Locations
-------

- `rust/clippy.toml` — shared by every crate under `rust/` that does
  not have a nearer `clippy.toml`. Clippy discovers it by walking up
  from each crate, so one file covers all the per-game `core`/`app`
  crates (each game is now its own workspace; there is no shared
  `rust/Cargo.toml` anymore).
- `rust/<project>/clippy.toml` — workspaces that keep their own file at
  the workspace root override the shared one for their crates. (The
  per-game files that used to live at e.g. `rust/tetris/clippy.toml`
  moved to `archive/rust/` with their prototypes; `rust/klondike/` is
  the remaining example.)
- `rust/klondike/clippy.toml` — stricter exception: sets all three flags
  to `false`, matching the klondike crates' per-crate
  `[lints.clippy] ... = "deny"` tables.

## Lint levels live in Cargo.toml, not here
-------

`clippy.toml` only carries the `allow-*-in-tests` carve-outs. The lint
set itself is declared per workspace:

```toml
# <workspace-root>/Cargo.toml (e.g. rust/chess/Cargo.toml) — members
# opt in with `[lints] workspace = true` in their own Cargo.toml.
[workspace.lints.rust]
unsafe_code = "warn"

[workspace.lints.clippy]
all = "warn"
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

The klondike crates override this with `deny` in their own
`[lints.clippy]` tables — a stricter level than the workspace default.

## Contents
-------

Bare keys (no `[tool.clippy]` section):

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
```

`true` exempts `.unwrap()`, `.expect()`, and `panic!()` inside `#[test]`
functions and `#[cfg(test)]` code. `false` applies the lints to tests as
well (klondike, othello).

> **Gotcha:** the exemption only covers code clippy recognizes as test
> code — `#[test]` functions and `#[cfg(test)]` modules. Free helper
> functions in `tests/` integration files that are *not* themselves
> `#[test]` are still linted. Have helpers return `Option`/`Result` and
> let the `#[test]` caller unwrap, or use `assert!`/`assert_eq!`
> (not covered by the `panic` lint).

## Usage
------

- `cargo clippy --all-targets -- -D warnings` (what `scripts/check.sh`
  and CI run) fails on any lint warning, so every `unwrap()`/`expect()`/
  `panic!()` in production code is a hard error.
- Fix violations at the root cause: `let ... else`, `if let`, `?` with
  `anyhow::Context`, or graceful fallback — see `rust/klondike` for the
  deny-level reference style.
- Do not add `#[allow(...)]` to production code (root `AGENTS.MD`).

For the full style rules, see `docs/RUST_STYLE_GUIDE.MD` §3.
