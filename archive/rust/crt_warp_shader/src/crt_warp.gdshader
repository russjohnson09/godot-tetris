// CRT edge-warping (barrel distortion), scanlines, and vignette shader for Godot 4 canvas items.
//
// Canonical copy embedded in the Rust extension (`src/lib.rs` uses `include_str!`).
// The demo project in `../../godot_crt_warp_shader/` carries an identical copy as `crt_warp.gdshader`.
shader_type canvas_item;

uniform float curvature : hint_range(0.0, 10.0, 0.1) = 2.0;
uniform float vignette_intensity : hint_range(0.0, 1.0, 0.01) = 0.4;
uniform bool scanlines_enabled = true;
uniform float scanline_density : hint_range(100.0, 2000.0, 10.0) = 800.0;

vec2 crt_curve(vec2 uv) {
	uv = uv * 2.0 - 1.0;
	vec2 offset = abs(uv.yx) / max(curvature, 0.001);
	uv = uv + uv * offset * offset;
	uv = uv * 0.5 + 0.5;
	return uv;
}

void fragment() {
	vec2 uv = crt_curve(UV);
	
	if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
		COLOR = vec4(0.0, 0.0, 0.0, 1.0);
	} else {
		vec4 col = (textureSize(SCREEN_TEXTURE, 0).x > 1) ? texture(SCREEN_TEXTURE, uv) * COLOR : COLOR;
		
		if (scanlines_enabled) {
			float s = sin(uv.y * scanline_density * 6.2831853);
			col.rgb *= (0.8 + 0.2 * s);
		}
		
		vec2 vig_uv = uv * (1.0 - uv.yx);
		float vignette = vig_uv.x * vig_uv.y * 15.0;
		vignette = pow(vignette, max(0.01, 1.0 - vignette_intensity));
		col.rgb *= clamp(vignette, 0.0, 1.0);
		
		COLOR = col;
	}
}
