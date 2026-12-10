# godot_tv_static_shader

A minimal Godot 4 project that uses the television-static shader extension in
`rust/tv_static_shader` (custom node type `TvStaticRect`, a `ColorRect` subclass that
renders animated TV static with a configurable `intensity`). It exists so the extension
has something to run in — see that directory's `README.MD` for full documentation of the
shader, the node, and the standalone `.gdshader` route.

## Layout

- `project.godot` — project settings (main scene: `res://main.tscn`, 640×360)
- `main.tscn` — a full-window `TvStaticRect` (`intensity = 0.85`) with a `TV STATIC` label
  on top of it (the label is a sibling drawn after the rect, so the static does not
  cover it)
- `main.gd` — prints the scene-set intensity, sets an out-of-range intensity to show the
  clamp (`1.5` → `1.0`) landing in the shader uniform, restores `0.85`, and then applies
  the identical standalone shader file to a plain `ColorRect` strip at the bottom
  (`intensity = 0.3`)
- `tv_static.gdshader` — the shader as a plain file, for use on any `CanvasItem` via a
  `ShaderMaterial`; identical to the copy embedded in the extension
  (`rust/tv_static_shader/src/tv_static.gdshader`) — keep them in sync
- `TvStaticShader.gdextension` — registers the extension; points at the built libraries
  under `rust/tv_static_shader/target/...`

## Building and running

Build the extension first (otherwise Godot replaces `TvStaticRect` with an invisible
placeholder and nothing runs):

```bash
cargo build --manifest-path rust/tv_static_shader/Cargo.toml
```

Then open this folder in Godot 4.x and press Play, or from the repository root:

```bash
godot --headless --import --path godot_tv_static_shader   # once
godot --headless --path godot_tv_static_shader --quit-after 180
```

Expected output:

```
TvStaticRect ready (intensity = 0.85)
initial intensity: 0.85
clamped intensity: 1.0
extension material present: true
extension shader intensity param: 1.0
restored intensity: 0.85
shader param after restore: 0.85
embedded shader code length: 1504
standalone shader file intensity param: 0.3
embedded code matches shader file: true
TV static demo ready
```

Visually: the window is filled with flickering grayscale static at 85% intensity over a
dark blue-black rect, and the bottom strip shows the same static at 30% over a dark red
rect — change `intensity` on the node (inspector or GDScript) to dial the static up or
down, down to `0.0` where the rect is just its flat `color`.
