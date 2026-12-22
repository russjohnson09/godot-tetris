@tool
extends Node2D
## One checker piece, as its own configurable scene object
## (scenes/piece.tscn). The board scene instantiates this per
## occupied square and calls setup().
##
## Draws the textured checker sprites (assets/textures/, CC0
## VerzatileDev pack — see docs/assets/used/CHECKERS_VERZATILEDEV.MD).
## The pack's two sides are light vs dark discs; the game's roles
## are "light"/"dark". Kings get a crown sprite on top (CC0
## FreeGameUI icon — docs/assets/used/FREEGAMEUI_CROWN.MD),
## falling back to crown dots when no texture is set.

@export var light_texture: Texture2D = null:
	set(value):
		light_texture = value
		queue_redraw()
@export var dark_texture: Texture2D = null:
	set(value):
		dark_texture = value
		queue_redraw()
## Crown overlay drawn on kings (assets/textures/crown_icon.svg,
## CC0 FreeGameUI — docs/assets/used/FREEGAMEUI_CROWN.MD). The
## source is a white silhouette, tinted by crown_color.
@export var crown_texture: Texture2D = null:
	set(value):
		crown_texture = value
		queue_redraw()
@export var crown_color: Color = Color(0.95, 0.75, 0.25):
	set(value):
		crown_color = value
		queue_redraw()
## Crown width as a fraction of the piece diameter.
@export var crown_scale: float = 0.62:
	set(value):
		crown_scale = value
		queue_redraw()
@export var crown_dot_color: Color = Color(0.933, 0.839, 0.686):
	set(value):
		crown_dot_color = value
		queue_redraw()
@export var radius: float = 24.0:
	set(value):
		radius = value
		queue_redraw()
@export var crown_dot_count: int = 5
@export var crown_dot_radius: float = 2.6
@export var crown_dot_distance: float = 9.0

var piece_role: String = "light"  ## "light" or "dark".
var is_king_piece: bool = false


func setup(role: String, king: bool) -> void:
	piece_role = role
	is_king_piece = king
	queue_redraw()


func _role_texture() -> Texture2D:
	return light_texture if piece_role == "light" else dark_texture


func _draw() -> void:
	var tex := _role_texture()
	if tex != null:
		var rect := Rect2(-radius, -radius, radius * 2.0, radius * 2.0)
		draw_texture_rect(tex, rect, false)
	if is_king_piece:
		_draw_crown()


func _draw_crown() -> void:
	if crown_texture != null:
		var size := radius * 2.0 * crown_scale
		var rect := Rect2(Vector2(-size / 2.0, -size / 2.0), Vector2(size, size))
		draw_texture_rect(crown_texture, rect, false, crown_color)
	else:
		_draw_crown_dots()


func _draw_crown_dots() -> void:
	for i in range(crown_dot_count):
		var angle := PI * (0.15 + 0.175 * float(i))
		var dot := Vector2(cos(angle) * crown_dot_distance, -sin(angle) * crown_dot_distance)
		draw_circle(dot, crown_dot_radius, crown_dot_color)
