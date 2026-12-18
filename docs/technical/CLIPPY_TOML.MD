# clippy.toml

A per-crate clippy configuration file that carves out exceptions for **tests only**.

Location
--------

`rust/<crate_name>/clippy.toml`

Purpose
-------

The repository's Rust style guide promotes `all = "warn"` and treats `unwrap_used`, `expect_used`, and `panic` as warnings in production code. Test code (`#[cfg(test)]` modules and `tests/` directories) is exempted from these restrictions via this file.

Contents
--------

The file contains `[tool.clippy]` section entries to allow specific lints in tests only:

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
```

These flags allow test code to use `unwrap()`, `expect()`, and `panic!()` without triggering clippy warnings, while production code must avoid them (or use `Result`/`?` propagation).

Usage
-----

- Place `clippy.toml` at the root of any Rust crate in the monorepo.
- When running `cargo clippy` from that crate's directory (or from the workspace root with `-p <crate>`), clippy will respect these exceptions for test code only.
- Any `unwrap()`, `expect()`, or `panic!()` outside of test code will still trigger warnings (and CI failures with `-D warnings`).

For more details, see the [Rust Style Guidelines](docs/RUST_STYLE_GUIDE.MD), section 3.