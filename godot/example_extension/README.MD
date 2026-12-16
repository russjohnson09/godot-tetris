# godot_example_extension

A minimal Godot 4 project that uses the bare-minimum example Rust
GDExtension in `rust/example_godot_extension` (custom node type
`ExampleGreeter`). It exists so the example extension has something to run
in — see that directory's `README.MD` for full build/Android/adaptation
instructions.

## Layout

- `project.godot` — project settings (main scene: `res://main.tscn`)
- `main.tscn` — a `Main` node (with `main.gd`) and an `ExampleGreeter` child
- `main.gd` — connects the `greeted` signal and calls `greet("Godot")`
- `ExampleGodotExtension.gdextension` — registers the extension; points at
  the built libraries under `rust/example_godot_extension/target/...`,
  including the Android arm64 paths produced by its `Dockerfile.android`

## Building and running

Build the extension first (otherwise Godot replaces `ExampleGreeter` with
an invisible placeholder and nothing runs):

```bash
cargo build --manifest-path rust/example_godot_extension/Cargo.toml
```

Then open this folder in Godot 4.x and press Play, or from the repository
root:

```bash
godot --headless --import --path godot_example_extension   # once
godot --headless --path godot_example_extension --quit-after 120
```

Expected output: `ExampleGreeter ready`, `Hello from Rust, Godot!`, the
`signal greeted: count=1` line, and `count: 1`.
