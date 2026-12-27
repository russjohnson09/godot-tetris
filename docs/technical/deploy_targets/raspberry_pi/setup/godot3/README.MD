# Godot 3 dependency setup on the Pi

Setup for the **Godot 3.6** engine and the native toolchain used to build
the Godot 3 GDNative crates (`godot/*_godot3/rust`) on this Raspberry Pi.
Godot 3's GLES2 backend is the only Godot renderer that can use the Pi 3's
VideoCore IV GPU; see
[`../../gles3_vs_gles2/README.MD`](../../gles3_vs_gles2/README.MD) for the
engine-level reason. The Godot 4 binary was removed from this machine, and
`godot` is now Godot 3.6.

## Engine: Godot 3.6

- Binary: `~/.local/opt/godot3/Godot_v3.6-stable_linux.arm64`
  (`3.6.stable.official.de2f0f147`)
- `~/.local/bin` symlinks (on PATH for interactive shells):
  - `godot`  -> `~/.local/opt/godot3/Godot_v3.6-stable_linux.arm64`
  - `godot3` -> same binary (explicit name for scripts that default to
    `godot3`, e.g. `GODOT3="${GODOT3:-godot3}"`)
- There is no `godot-4` on this machine anymore; Godot 4 was removed
  (GLES2-only GPU makes it unusable on the Pi 3).

Verify:

```sh
godot --version    # 3.6.stable.official.de2f0f147
```

## Rust / cargo

Rust is installed via `rustup` with the toolchain pinned by
`rust/rust-toolchain.toml`. Cargo's bin directory is on PATH for
interactive shells:

- `~/.bashrc` sources `~/.cargo/env` (the standard rustup snippet), which
  prepends `~/.cargo/bin` to PATH. `~/.profile` includes `~/.bashrc`, so
  login shells get it too.

Verify:

```sh
command -v cargo && cargo --version
```

Non-interactive shells (cron, CI runners, `ssh host cmd`) do not source
`~/.bashrc`; export the PATH there explicitly if a job needs cargo:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

## libclang for the GDNative bindgen build

The vendored `gdnative-sys` (`rust/vendor/gdnative-sys`) runs `bindgen`
on the Godot C headers, and `bindgen` loads `libclang` at build time.
`libclang` is not installed system-wide; the Debian `libclang-19`
library was extracted to a user path:

- Extraction: `~/.local/opt/libclang19/root/usr/lib/llvm-19/lib/`
  (`libclang-19.so.1`; `libLLVM.so.19.1` is already installed system-wide
  via `libllvm19`).
- libclang cannot find its own resource headers (e.g. `stdbool.h`,
  `stdint.h`) from that extraction automatically, so the clang 19 builtin
  include dir must be passed to bindgen.

Export these before any GDNative build:

```sh
export LIBCLANG_PATH="$HOME/.local/opt/libclang19/root/usr/lib/llvm-19/lib"
export BINDGEN_EXTRA_CLANG_ARGS="-I$HOME/.local/opt/libclang19/root/usr/lib/llvm-19/lib/clang/19/include"
```

### Building the GDNative crates

`godot/board_games_godot3/build.sh` loops over all seven crates. Use the
vendored API JSON (`--no-default-features`, what CI uses) so no Godot
binary is needed during the build:

```sh
cd godot/board_games_godot3
export PATH="$HOME/.cargo/bin:$PATH" \
       LIBCLANG_PATH="$HOME/.local/opt/libclang19/root/usr/lib/llvm-19/lib" \
       BINDGEN_EXTRA_CLANG_ARGS="-I$HOME/.local/opt/libclang19/root/usr/lib/llvm-19/lib/clang/19/include" \
       NO_DEFAULT_FEATURES=1
sh build.sh
```

The first build compiles the `gdnative` stack for every crate and takes a
while on the Pi; subsequent builds are incremental.

### Skipping the checkers WebRTC stack

The checkers crate's online play pulls the full native WebRTC/Firebase
stack (`webrtc`, tokio, rustls, aws-lc, reqwest...) — the bulk of a Pi
build (checkers alone took ~45 min on the Pi 3). For local single-player
play, set `NO_NETWORK=1` to build checkers against the same lightweight
stub the wasm build uses (online-play actions then return an error):

```sh
NO_DEFAULT_FEATURES=1 NO_NETWORK=1 sh build.sh
```

`NO_NETWORK` only affects the `checkers_godot3` crate (its `network`
default feature); the other six crates are unchanged. CI exports keep
online play by re-enabling the feature (`--features network`).

### Troubleshooting

- **`Unable to find libclang`** (bindgen panic) — `LIBCLANG_PATH` is not
  set or points at a directory without `libclang-*.so`.
- **`fatal error: 'stdbool.h' file not found`** (clang diagnostic) —
  `BINDGEN_EXTRA_CLANG_ARGS` is missing the clang 19 builtin include dir.
- **`class_docs.rs: read_dir("docs") ... NotFound`** while building
  `gdnative-bindings` — a previous `custom-godot` build (default cargo
  features) deletes the shipped `docs/` XML folder from the crate's cargo
  registry cache before regenerating it; if that regeneration fails, the
  folder is left missing even for `--no-default-features` builds. Restore
  it from the `.crate` archive:

  ```sh
  cd "$HOME/.cargo/registry/src/index.crates.io-"*/
  tar xzf "$HOME/.cargo/registry/cache/index.crates.io-"*/gdnative-bindings-0.11.3.crate \
      gdnative-bindings-0.11.3/docs
  ```