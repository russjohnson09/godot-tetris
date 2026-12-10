# example_godot_extension — bare-minimum Rust GDExtension

A new, minimal example [Godot 4](https://godotengine.org/) GDExtension written
in Rust with [godot-rust](https://godot-rust.github.io/book/intro/) (`godot`
crate `0.2`, the same version every other extension in this repository uses).

The real extensions in this repository (`rust/othello/othello_godot`,
`rust/soundboard/soundboard_godot`, `rust/tetris/tetris_godot`,
`rust/openrouter_chat/openrouter_chat_godot`) each wrap a larger crate with
game/business logic. This one deliberately does not: **one crate, one source
file, one dependency**, demonstrating only the pieces every Rust GDExtension
is built from. Copy this directory as a starting point for a new extension.

## Layout

| Path | What it is |
| --- | --- |
| `Cargo.toml` | Single package, `crate-type = ["cdylib"]` (Godot loads a shared library), sole dependency `godot = "0.2"` |
| `src/lib.rs` | The whole extension: the `#[gdextension]` entry point, one `GodotClass` node (`ExampleGreeter`, based on `Node`) with one `#[export]` property (`greeting`), two `#[func]`s (`greet`, `get_count`, plus `reset_count`) and one `#[signal]` (`greeted`) |
| `Dockerfile.android` | Cross-compiles the library for Android (arm64-v8a by default) and copies the `.so` out to a mounted `/out` directory — see [Android](#android-docker) below |
| `.dockerignore` | Keeps a host-built `target/` out of the Docker build context |
| `../../godot_example_extension/` | The minimal Godot project that uses the extension: `project.godot`, `main.tscn` (a `Main` node + an `ExampleGreeter` child), `main.gd` (calls the node), and `ExampleGodotExtension.gdextension` (registers the library and lists the per-platform paths, including Android) |

## Build for your editor (host)

From the repository root:

```bash
cargo build --manifest-path rust/example_godot_extension/Cargo.toml
# Linux:   rust/example_godot_extension/target/debug/libexample_godot_extension.so
# Windows: rust/example_godot_extension/target/debug/example_godot_extension.dll
# Add --release for the release library; the .gdextension file lists both.
```

**Build before opening the project in Godot.** If the library is missing,
Godot replaces `ExampleGreeter` with an invisible placeholder node and
`main.gd` fails — that symptom means "extension not built", not a broken
scene (the same caveat as `godot_othello/README.md`).

Then open `godot_example_extension/` in Godot 4.x and press Play, or run it
headlessly (Linux: `godot-4`; Windows: the `Godot_*.exe` console build):

```bash
godot --headless --import --path godot_example_extension   # once, to register the extension
godot --headless --path godot_example_extension --quit-after 120
```

Expected output:

```
ExampleGreeter ready
Hello from Rust, Godot!
signal greeted: count=1
Hello from Rust, Godot!
count: 1
```

## Using it from GDScript

```gdscript
var greeter = $ExampleGreeter
greeter.greeting = "Hello from Rust"   # exported property (also in the inspector)
greeter.greeted.connect(_on_greeted)   # signal(count: int)

var message: String = greeter.greet("Godot")  # "Hello from Rust, Godot!"
print(greeter.get_count())                    # 1
greeter.reset_count()
```

That is the complete surface: add `#[func]`s, `#[signal]`s and `#[export]`s to
`ExampleGreeter` (or add more `#[derive(GodotClass)]` types) as your extension
grows. Rust state that GDScript should not touch directly stays a plain field
behind those functions, as `count` shows.

## Android (Docker)

`Dockerfile.android` cross-compiles **just the shared library** for Android
with `cargo-ndk` and the Android NDK — no Godot editor, export templates,
JDK or Android SDK packages are needed for this step, so the image stays
much smaller than `build-scripts/Dockerfile`. The resulting `.so` is what a
Godot Android export embeds; building/signing the APK itself is described in
`build-scripts/README.MD` ("Export the Android APK") and
`example_workflows/build-godot-openrouter-chat-android.yml`.

```bash
# From the repository root; the build context is the extension directory.
docker build -f rust/example_godot_extension/Dockerfile.android \
  -t example-godot-extension/android:example \
  rust/example_godot_extension
mkdir -p out
docker run --rm -v "$PWD/out:/out" example-godot-extension/android:example
# -> ./out/libexample_godot_extension.so   (ELF 64-bit, ARM aarch64)
```

Stage the library where `godot_example_extension/ExampleGodotExtension.gdextension`
declares it (cargo-ndk's output path, so no renaming trick is needed):

```bash
mkdir -p rust/example_godot_extension/target/aarch64-linux-android/debug
cp out/libexample_godot_extension.so \
   rust/example_godot_extension/target/aarch64-linux-android/debug/
```

Build args (see the header of `Dockerfile.android` for details):

| Arg | Default | Meaning |
| --- | --- | --- |
| `CARGO_PROFILE` | `debug` | `debug` or `release`; selects the `android.debug.arm64` vs `android.release.arm64` `.gdextension` entry to stage into |
| `ANDROID_ABI` | `arm64-v8a` | Android ABI. Must be paired with its Rust target below; the Dockerfile fails early if they do not match. Only `arm64-v8a` is declared in the example project's `.gdextension` file — add entries for other ABIs to ship them |
| `ANDROID_TARGET` | `aarch64-linux-android` | Rust target for `ANDROID_ABI`: `arm64-v8a` → `aarch64-linux-android`, `armeabi-v7a` → `armv7-linux-androideabi`, `x86_64` → `x86_64-linux-android` (emulator), `x86` → `i686-linux-android` |
| `ANDROID_NDK_ZIP` | `android-ndk-r27c-linux.zip` | NDK zip from Google's repository (r27c = NDK `27.2.12479018`, the version pinned by `build-scripts/Dockerfile` and `.github/workflows/build-extensions.yml` — keep them in sync) |
| `RUST_TOOLCHAIN` | `stable` | rustup toolchain channel |

Example — release build for the Android emulator's `x86_64` ABI:

```bash
docker build -f rust/example_godot_extension/Dockerfile.android \
  --build-arg CARGO_PROFILE=release \
  --build-arg ANDROID_ABI=x86_64 \
  --build-arg ANDROID_TARGET=x86_64-linux-android \
  -t example-godot-extension/android:x86_64-release \
  rust/example_godot_extension
```

Notes:

- Debug `.so`s are large (~78 MB here, unstripped with debug info) and slow;
  ship the `release` profile (~4 MB) in real exports.
- Running the image only copies the library to `/out`; without a volume
  mount it is discarded with the container.
- Windows shell equivalent for the volume: `-v "${PWD}/out:/out"` in
  PowerShell, as usual.

## Adapting this example to your own extension

1. Rename the package in `Cargo.toml` — the library file follows it
   (`lib<package>.so` / `<package>.dll`), so update every path in your
   project's `.gdextension` file (host debug/release **and** the
   `target/aarch64-linux-android/<profile>/` Android entries).
2. Rename `ExampleGodotExtension` / `ExampleGreeter` in `src/lib.rs` to your
   extension/node names; the class name is what GDScript and `.tscn` files
   reference.
3. In `Dockerfile.android`, update the `-p <package>` build argument, the
   `OUTPUT_SO` filename, and the `COPY` lines if your crate lives in a
   workspace or depends on sibling crates (copy those crates too, as
   `build-scripts/Dockerfile.record-video` does for `rust/othello` +
   `rust/soundboard`).
4. Keep the `godot` crate version compatible with the Godot version your
   project targets (this repository's projects are Godot 4.7 and use
   `godot = "0.2"`, `compatibility_minimum = 4.1`).
5. If your extension links native C libraries that have no Android build,
   the Android cross-compile will fail at link time — that is a property of
   the dependency, not of this template (this example has none, which is
   what makes it a clean starting point).

## Troubleshooting

- **`ExampleGreeter` is an invisible placeholder / "class not found"** —
  the host library for your OS/editor was not built, or is not at the path
  the `.gdextension` file declares. Re-run the host `cargo build` above.
- **Godot logs `Can't open dynamic library`** — same cause, or the file at
  that path is built for another OS/architecture (e.g. the Android `.so`
  staged into the Linux `target/debug/` path). Each platform/architecture
  needs its own library at its own `.gdextension` path.
- **APK runs but the node is missing on device** — the Android `.so` was
  built but not staged at the `android.*.arm64` path before exporting, or
  it was built for a different ABI than the device/export. Re-stage per
  the Android section above.
