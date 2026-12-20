shader_type canvas_item;
// Renders a card as a translucent greyscale silhouette. Used for the
// empty-foundation ace ghosts (foundation.tscn > Ghost).

void fragment() {
	vec4 c = texture(TEXTURE, UV);
	float lum = dot(c.rgb, vec3(0.299, 0.587, 0.114));
	COLOR = vec4(vec3(lum), c.a * 0.35);
}
