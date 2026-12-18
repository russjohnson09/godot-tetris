# clippy.toml

A per-crate clippy configuration file that enforces strict linting for all code including tests.

## Location
-------

`rust/<crate_name>/clippy.toml`

## Purpose
-------

The repository's Rust style guide promotes strict clippy configuration:
- `all = "pedantic"` minimum for core crates (Tier A)
- Warnings are promoted to errors (`-D warnings`)
- Production code must avoid `unwrap()`, `expect()`, and `panic!()`
- Test code (`#[cfg(test)]` modules and `tests/` directories) should also avoid these patterns

## Contents
-------

The file contains `[tool.clippy]` section entries to enforce strict linting:

```toml
[tool.clippy]
all = "pedantic"
allow-unwrap-in-tests = false
allow-expect-in-tests = false
allow-panic-in-tests = false
```

These flags enforce strict clippy warnings for both production and test code. Setting `allow-*` flags to `false` ensures test code also avoids `unwrap()`, `expect()`, and `panic!()` patterns, encouraging proper error handling throughout.

## Usage
------

- Place `clippy.toml` at the root of any Rust crate in the monorepo.
- When running `cargo clippy` from that crate's directory (or from the workspace root with `-p <crate>`), clippy will enforce strict warnings for all code.
- Any `unwrap()`, `expect()`, or `panic!()` in production or test code will trigger warnings (and CI failures with `-D warnings`).
- If a specific test absolutely requires an exception, it must be justified in a comment and reviewed.

For more details, see the [Rust Style Guidelines](docs/RUST_STYLE_GUIDE.MD), section 3.