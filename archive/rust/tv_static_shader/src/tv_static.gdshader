// Television-style static for Godot 4 canvas items.
//
// Canonical copy embedded in the Rust extension (`src/lib.rs` uses
// `include_str!` on this file). The demo project in
// `../../godot_tv_static_shader/` carries an identical copy as
// `tv_static.gdshader` for use without the extension -- keep them in sync.
//
// Background: https://en.wikipedia.org/wiki/Noise_(video) -- the random
// dot/snow pattern seen when an analog receiver picks up atmospheric and
// radiated electromagnetic noise instead of a transmission.
//
// `intensity` (0.0 = unchanged, 1.0 = pure static) is a shader uniform, so
// it can be driven from a ShaderMaterial on any CanvasItem, e.g.:
//
//   var material := ShaderMaterial.new()
//   material.shader = load("res://tv_static.gdshader")
//   material.set_shader_parameter("intensity", 0.5)
//
// `mode` selects the kind of static (see docs/STATIC_VARIATIONS.MD in the
// Rust extension for the full description and tuning recipes):
//
//   0 "Fine Snow"     original per-pixel white noise, updated ~24 fps
//   1 "Blocky Waves"  big posterized blocks, stepped row tearing, and a
//                     diagonal radio-wave front sweeping the picture
//   2 "Weak Signal"   larger slower blocks whose coverage breathes with
//                     traveling interference waves, so the underlying
//                     image almost -- but never quite -- locks in
//
// `block_size`, `wave_frequency` and `wave_speed` shape modes 1 and 2.
// In those modes the waves are evaluated once per block (not per pixel),
// so the static stays made of flat squares and the waves only shift which
// brightness zone each block falls in.
shader_type canvas_item;

uniform float intensity : hint_range(0.0, 1.0, 0.01) = 0.75;
uniform int mode : hint_enum("Fine Snow", "Blocky Waves", "Weak Signal") = 0;
uniform float block_size : hint_range(2.0, 32.0, 1.0) = 8.0;
uniform float wave_frequency : hint_range(0.5, 20.0, 0.1) = 4.0;
uniform float wave_speed : hint_range(0.0, 10.0, 0.1) = 1.5;

// Cheap per-pixel hash: turns a 2D seed into a pseudo-random 0.0..1.0 value.
float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}

// Snap a noise value to 5 brightness levels (0.0, 0.25, ..., 1.0), the
// coarse quantization that makes the blocky modes look chunky.
float posterize(float n) {
	return floor(n * 4.99) / 4.0;
}

// One random value per `cell_size`-pixel block instead of per pixel, so
// the static is made of big squares (seeded by the frame counter).
float block_noise(vec2 coord, float frame, float cell_size) {
	vec2 cell = floor(coord / max(cell_size, 1.0));
	return hash(cell + vec2(frame * 17.0, frame * 31.0));
}

// Pixel coordinates of the centre of the block containing `coord`.
vec2 cell_center(vec2 coord, float cell_size) {
	float cell = max(cell_size, 1.0);
	return floor(coord / cell) * cell + cell * 0.5;
}

// A wavefront sweeping diagonally: `wave_frequency` wavelengths per
// 1000px of (x + y) travel, travelling at `wave_speed` cycles per second.
// (A fixed pixel-space wavelength, so the wave scale stays the same at
// any window size instead of stretching with the rect.) Evaluated at a
// block centre, so every block gets one flat wave value. Returns 0.0..1.0.
float diag_wave(vec2 cell_px, float time) {
	float phase = ((cell_px.x + cell_px.y) / 1000.0) * wave_frequency * 6.28318;
	phase -= time * wave_speed * 6.28318;
	return 0.5 + 0.5 * sin(phase);
}

// Horizontal interference bands at twice the diagonal wave's spatial
// frequency (per 500px of y travel, so the two patterns visibly beat
// against each other), likewise evaluated per block. Returns 0.0..1.0.
float horiz_wave(vec2 cell_px, float time) {
	float phase = (cell_px.y / 500.0) * wave_frequency * 6.28318;
	phase -= time * wave_speed * 6.28318;
	return 0.5 + 0.5 * sin(phase);
}

// Sideways block-row tearing: each block row is shifted by a whole number
// of half-block steps (-1, 0 or +1), chosen by a sine of the row index so
// the steps travel up the picture in waves. Quantizing to steps (instead
// of a continuous sine offset) keeps the blocks square-edged, like a
// loose antenna connection dragging the reception around.
vec2 wave_tear_offset(float frag_y, float cell_size, float time) {
	float band = floor(frag_y / max(cell_size, 1.0));
	float sway = sin(band * 0.55 - time * wave_speed * 3.14159);
	float steps = clamp(floor(sway * 2.0 + 0.5), -1.0, 1.0);
	return vec2(steps * cell_size * 0.5, 0.0);
}

// Mode 0, the original: fine per-pixel snow at ~24 fps plus a subtle
// rolling brightness band. Coverage is always full (alpha = 1.0).
vec4 mode_fine_snow(vec2 uv, vec2 fragcoord, float time) {
	float frame = floor(time * 24.0);
	float noise = hash(fragcoord + vec2(frame * 17.0, frame * 31.0));
	float roll = fract(uv.y - time * 0.08);
	float band = 0.9 + 0.1 * smoothstep(0.0, 0.25, roll) * smoothstep(0.45, 0.25, roll);
	return vec4(vec3(noise * band), 1.0);
}

// Mode 1: big posterized blocks updated ~12 fps, torn sideways in stepped
// rows, brightened as the diagonal wavefront passes over them. The wave
// gain is posterized together with the noise, so each block is one flat
// square at one of 5 brightness levels.
vec4 mode_blocky_waves(vec2 uv, vec2 fragcoord, float time) {
	float frame = floor(time * 12.0);
	vec2 torn = fragcoord + wave_tear_offset(fragcoord.y, block_size, time);
	vec2 centre = cell_center(torn, block_size);
	float noise = block_noise(torn, frame, block_size);
	float gain = 0.75 + 0.35 * diag_wave(centre, time) + 0.15 * horiz_wave(centre, time);
	return vec4(vec3(posterize(clamp(noise * gain, 0.0, 1.0))), 1.0);
}

// Mode 2: even larger, slower blocks (~8 fps). The traveling-wave mask
// (evaluated per block) modulates both brightness and coverage: at a wave
// crest the blocks are bright and coverage is 100% -- interference
// overwhelms the signal; in a trough brightness drops and coverage thins
// to 45%, so the image underneath ghosts through the flat blocks -- a
// weak signal almost locking in, never clear.
vec4 mode_weak_signal(vec2 uv, vec2 fragcoord, float time) {
	float frame = floor(time * 8.0);
	float cell = block_size * 2.0;
	vec2 torn = fragcoord + wave_tear_offset(fragcoord.y, cell, time);
	vec2 centre = cell_center(torn, cell);
	float noise = block_noise(torn, frame, cell);
	float wave = diag_wave(centre, time) * 0.55 + horiz_wave(centre, time) * 0.45;
	float gain = 0.65 + 0.45 * wave;
	return vec4(vec3(posterize(clamp(noise * gain, 0.0, 1.0))), mix(0.45, 1.0, wave));
}

void fragment() {
	vec4 static_layer;
	if (mode == 1) {
		static_layer = mode_blocky_waves(UV, FRAGCOORD.xy, TIME);
	} else if (mode == 2) {
		static_layer = mode_weak_signal(UV, FRAGCOORD.xy, TIME);
	} else {
		static_layer = mode_fine_snow(UV, FRAGCOORD.xy, TIME);
	}
	// Each mode returns a coverage multiplier: 1.0 for modes 0/1, and the
	// wave-driven 0.45..1.0 for mode 2, so `intensity` always scales the
	// overall mix over the item's own color/texture.
	COLOR.rgb = mix(COLOR.rgb, static_layer.rgb, intensity * static_layer.a);
}
