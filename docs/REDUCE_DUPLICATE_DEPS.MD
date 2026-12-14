# Reducing Duplicate Rust Dependencies

## Investigation

The repository contains **27+ independent Rust projects** under `rust/`, each with its own `Cargo.toml` and `Cargo.lock`. Currently there is **no top-level Cargo workspace** at `rust/Cargo.toml`. Each project builds and resolves its dependencies independently.

### Dependency duplication

- **ggez** is the most common shared dependency. Most projects depend on it:
  - 12 projects use `ggez = "0.10.0"` (checkers, chess, chinese_checkers, golf, golf_kids, klondike, mancala, marbles, peggle, pyramid, scrabble, tripeaks)
  - 2 projects use `ggez = "0.9.3"` (openrouter_chat, tetris)
  - 1 project uses `ggez = "0.9.1"` (openrouter_chat/ggegui)

- Since each project has its own `Cargo.lock` and resolves dependencies in its own `target/` directory, **ggez (and all its transitive dependencies) are compiled and stored separately for each project**. When building multiple projects, the same ggez 0.10.0 ends up in multiple `target/` directories, duplicating the same code.

- Different major versions (0.9.x vs 0.10.x) cannot share compiled artifacts anyway, but even within the same version (0.10.0), each project gets its own copy.

### How a shared workspace would help

A Cargo [workspace](https://doc.rust-lang.org/book/ch14-workspaces.html) at the `rust/` level could combine all library crates under a single workspace, allowing Cargo to:

1. **Resolve dependencies once** for the entire workspace instead of per-project
2. **Share compiled artifacts** in a single `target/` directory at the workspace root
3. **Avoid redundant downloads** and compilation of identical dependencies across projects

For example, a top-level `rust/Cargo.toml` with:

```toml
[workspace]
members = [
  "checkers",
  "chess",
  "chinese_checkers",
  "golf",
  "golf_kids",
  "klondike",
  "mancala",
  "marbles",
  "microphone",
  "othello",
  "peggle",
  "pyramid",
  "scrabble",
  "speech_synthesis",
  "stylophone",
  "tetris",
  "tetromino_sheet",
  "tripeaks",
  "tts_wrapper",
  "tv_static_shader",
]
```

Would allow all library packages (`core/` subdirectories) to share one `target/` directory, reducing disk usage and build time.

### Caveats

- Some projects use **different ggez versions** (0.9.x vs 0.10.x). A workspace cannot unify different major versions of the same crate — each version would still get its own cache entry.
- Projects that depend on application-specific binaries (e.g., `golf_kids_gui` using `ggez` for GUI) may still need per-project builds.
- Moving to a workspace is **optional** and would require updating `Cargo.toml` files to remove `[[bin]]` entries that conflict with workspace bin resolution, or using `workspace = true` in each member.

### Status: recommendation 1 implemented for the ggez 0.10 projects

`rust/Cargo.toml` now exists as a virtual workspace containing the
`core/`, `app/` (and `klondike/update_cards`) crates of the eleven
ggez 0.10 projects: checkers, chess, chinese_checkers, golf,
klondike, mancala, marbles, peggle, pyramid, scrabble and tripeaks.
They share a single `rust/Cargo.lock` and `rust/target/`, so ggez
0.10.0 and its transitive dependencies compile once instead of
eleven times. Build/test them via the shared manifest, e.g.
`cargo run --manifest-path rust/Cargo.toml -p checkers_app`; the old
per-project `rust/<game>/Cargo.toml` workspace manifests (and their
individual lockfiles) were removed in favour of this one.

One correction to the investigation above: the duplicated ggez
dependency lived in the `app/` crates, not the `core/` crates (every
`core/` crate is dependency-free), so recommendation 1 was
implemented for `core/` **and** `app/` together — moving only the
cores would have combined no dependencies at all. Projects on
ggez 0.9.x (tetris, openrouter_chat) and every other project under
`rust/` keep their own workspaces and are listed in the shared
manifest's `exclude`, per recommendations 2–3. Cross-workspace path
dependencies (e.g. golf_kids → golf_core, klondike_app → soundboard)
continue to work unchanged.

### Recommendations

1. **Create a workspace** at `rust/Cargo.toml` to share dependencies among library crates (`core/` packages). This eliminates duplicate dependency compilation for projects using the same ggez version. *(Implemented — see status note above.)*
2. **Keep projects with different ggez versions** (0.9.x vs 0.10.x) as separate workspace members; they will each get their own compiled artifacts, which is unavoidable.
3. **Consider unifying ggez versions** across projects where possible — ideally all projects would use the same major version to maximize sharing.
4. **Monitor `target/` directory sizes** after converting to a workspace to measure the reduction in disk usage.

### Cargo workspace documentation

- [The Cargo Book: Workspaces](https://doc.rust-lang.org/book/ch14-workspaces.html)
- [Cargo Workspace Manifest Reference](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Managing Multiple Projects with Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html#multi-project-workspaces)
