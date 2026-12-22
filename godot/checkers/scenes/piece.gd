extends Node2D
## One checker piece, as its own configurable scene object
## (scenes/piece.tscn). The board scene instantiates this per
## occupied square and calls setup(); every visual knob below is
## an @export, so restyling pieces (colours, radius, crown dots)
## is done in the inspector without touching code.
##
## Draws the textured checker sprites (assets/textures/, CC0
## VerzatileDev pack — see docs/assets/used/CHECKERS_VERZATILEDEV.MD)
## when the role textures are set, falling back to the old
## procedural disc otherwise. Kings keep the crown dots either way.

## The pack's two sides are light vs dark discs; the game's roles
## stay "red"/"black" (red maps to the light sprite, black to the
## dark one — see docs/assets/used/CHECKERS_VERZATILEDEV.MD).
@export var light_texture: Texture2D = null:
	set(value):
		light_texture = value
		queue_redraw()
@export var dark_texture: Texture2D = null:
	set(value):
		dark_texture = value
		queue_redraw()
@export var red_color: Color = Color(0.776, 0.204, 0.157):
	set(value):
		red_color = value
		queue_redraw()
@export var black_color: Color = Color(0.125, 0.125, 0.149):
	set(value):
		black_color = value
		queue_redraw()
@export var edge_color: Color = Color(0.078, 0.063, 0.047):
	set(value):
		edge_color = value
		queue_redraw()
@export var ring_color: Color = Color(0.933, 0.839, 0.686):
	set(value):
		ring_color = value
		queue_redraw()
@export var crown_dot_color: Color = Color(0.933, 0.839, 0.686):
	set(value):
		crown_dot_color = value
		queue_redraw()
@export var radius: float = 24.0:
	set(value):
		radius = value
		queue_redraw()
@export var edge_extra: float = 2.0
@export var ring_inset: float = 7.0
@export var ring_width: float = 2.5
@export var crown_dot_count: int = 5
@export var crown_dot_radius: float = 2.6
@export var crown_dot_distance: float = 9.0

var piece_role: String = "red"  ## "red" or "black".
var is_king_piece: bool = false


func setup(role: String, king: bool) -> void:
	piece_role = role
	is_king_piece = king
	queue_redraw()


func _base_color() -> Color:
	return red_color if piece_role == "red" else black_color


func _role_texture() -> Texture2D:
	return light_texture if piece_role == "red" else dark_texture


func _draw() -> void:
	var tex := _role_texture()
	if tex != null:
		var rect := Rect2(-radius, -radius, radius * 2.0, radius * 2.0)
		draw_texture_rect(tex, rect, false)
	else:
		draw_circle(Vector2.ZERO, radius + edge_extra, edge_color)
		draw_circle(Vector2.ZERO, radius, _base_color())
		draw_arc(Vector2.ZERO, radius - ring_inset, 0.0, TAU, 48, ring_color, ring_width)
	if is_king_piece:
		_draw_crown_dots()


func _draw_crown_dots() -> void:
	for i in range(crown_dot_count):
		var angle := PI * (0.15 + 0.175 * float(i))
		var dot := Vector2(cos(angle) * crown_dot_distance, -sin(angle) * crown_dot_distance)
		draw_circle(dot, crown_dot_radius, crown_dot_color)
