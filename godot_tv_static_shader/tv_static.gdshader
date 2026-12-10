// Television-style static for Godot 4 canvas items.
//
// Canonical copy embedded in the Rust extension (`src/lib.rs` uses
// `include_str!` on this file). The demo project in
// `../../godot_tv_static_shader/` carries an identical copy as
// `tv_static.gdshader` for use without the extension -- keep them in sync.
//
// `intensity` (0.0 = unchanged, 1.0 = pure static) is a shader uniform, so
// it can be driven from a ShaderMaterial on any CanvasItem, e.g.:
//
//   var material := ShaderMaterial.new()
//   material.shader = load("res://tv_static.gdshader")
//   material.set_shader_parameter("intensity", 0.5)
shader_type canvas_item;

uniform float intensity : hint_range(0.0, 1.0, 0.01) = 0.75;

// Cheap per-pixel hash: turns a 2D seed into a pseudo-random 0.0..1.0 value.
float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}

void fragment() {
	// Quantize TIME so the noise jumps roughly 24 times a second,
	// like the flicker of untuned analog television.
	float frame = floor(TIME * 24.0);
	float noise = hash(FRAGCOORD.xy + vec2(frame * 17.0, frame * 31.0));

	// Subtle moving brightness band, for a hint of the rolling
	// interference seen on old CRT broadcasts. `fract` wraps it
	// around the rect so there is no hard edge.
	float roll = fract(UV.y - TIME * 0.08);
	float band = 0.9 + 0.1 * smoothstep(0.0, 0.25, roll) * smoothstep(0.45, 0.25, roll);

	vec3 static_color = vec3(noise * band);
	COLOR.rgb = mix(COLOR.rgb, static_color, intensity);
}
