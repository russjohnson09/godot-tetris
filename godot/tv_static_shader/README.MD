# godot_tv_static_shader

A minimal Godot 4 project that uses the television-static shader extension in
`rust/tv_static_shader` (custom node type `TvStaticRect`, a `ColorRect` subclass that
renders animated TV static with a configurable `intensity` and three selectable
variations — fine snow, blocky waves, and a weak-signal ghost; see
`rust/tv_static_shader/docs/STATIC_VARIATIONS.MD`). It exists so the extension
has something to run in — see that directory's `README.MD` for full documentation of the
shader, the node, and the standalone `.gdshader` route.

## Layout

- `project.godot` — project settings (main scene: `res://main.tscn`, 640×360)
- `main.tscn` — a full-window `TvStaticRect` (`intensity = 1.0`) with a `TV STATIC` label
  on top of it (the label is a sibling drawn after the rect, so the static does not
  cover it)
- `main.gd` — prints the scene-set intensity, sets an out-of-range intensity to show the
  clamp (`1.5` → `1.0`) landing in the shader uniform, restores `0.85`, cycles the
  rect through the blocky-waves and weak-signal variations (printing the clamped
  `mode`/`block_size`/`wave_frequency`/`wave_speed` values) and back to fine snow,
  and then applies the identical standalone shader file to a plain `ColorRect` strip
  at the bottom (`intensity = 0.3`, `mode = 2` — weak signal)
- `tv_static.gdshader` — the shader as a plain file, for use on any `CanvasItem` via a
  `ShaderMaterial`; identical to the copy embedded in the extension
  (`rust/tv_static_shader/src/tv_static.gdshader`) — keep them in sync
- `TvStaticShader.gdextension` — registers the extension; points at the built libraries
  under `rust/tv_static_shader/target/...`; declares `compatibility_minimum = 4.3`
  because the extension registers its editor descriptions (F1 help, inspector
  tooltips for `TvStaticRect` and its exported properties) via godot-rust's
  `register-docs` feature, which needs Godot 4.3+ in the editor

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
TvStaticRect ready (intensity = 1)
initial intensity: 1.0
clamped intensity: 1.0
extension material present: true
extension shader intensity param: 1.0
restored intensity: 0.85
shader param after restore: 0.85
blocky waves mode: 1
clamped mode: 2
clamped block size: 32.0
block size: 12.0
wave frequency: 6.0
wave speed: 2.5
weak signal mode: 2
mode shader param: 2
embedded shader code length: 7070
standalone shader file intensity param: 0.3
standalone shader file mode param: 2
embedded code matches shader file: true
TV static demo ready
```

Visually: the window is filled with flickering grayscale static at 85% intensity over a
dark blue-black rect (finely grained fine snow, after the demo cycles through the
other variations and restores it), and the bottom strip shows the weak-signal
variation at 30% over a dark red rect — large blocks thinning in traveling-wave
troughs. Change `intensity` (and `mode`/`block_size`/`wave_frequency`/`wave_speed`)
on the node (inspector or GDScript) to dial the static up or down and switch
variations, down to `intensity = 0.0` where the rect is just its flat `color`.
