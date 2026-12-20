shader_type canvas_item;
// Renders a card as a translucent tinted silhouette with a light
// border, used for the empty-foundation ace ghosts
// (foundation.tscn > Ghost).

uniform vec4 border_color : source_color = vec4(1.0, 1.0, 1.0, 0.9);
uniform float fill_alpha = 0.3;
uniform float border_px = 6.0;

void fragment() {
	vec4 c = texture(TEXTURE, UV);
	vec2 px = UV / TEXTURE_PIXEL_SIZE;
	vec2 sz = 1.0 / TEXTURE_PIXEL_SIZE;
	float d = min(min(px.x, sz.x - px.x), min(px.y, sz.y - px.y));
	bool edge = d < border_px && c.a > 0.01;
	COLOR = edge ? border_color : vec4(c.rgb, c.a * fill_alpha);
}
