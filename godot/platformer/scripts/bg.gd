class_name Backdrop
extends Node2D
## Parallax city backdrop: tiles the mega-bot pack's bg.png across
## the level width. Drawn once — the parent Parallax2D moves the
## whole node, so _draw never needs to run again.

const TEX: Texture2D = preload("res://assets/bg.png")
const VIEW_HEIGHT_PX: float = 280.0

## Set by level.gd once the level width is known.
var level_width_px: float = 2240.0


func _ready() -> void:
	queue_redraw()


func _draw() -> void:
	var tile_size: Vector2 = TEX.get_size()
	var x: float = 0.0
	while x < level_width_px:
		var y: float = 0.0
		while y < VIEW_HEIGHT_PX:
			draw_texture_rect_region(
				TEX,
				Rect2(x, y, tile_size.x, tile_size.y),
				Rect2(Vector2.ZERO, tile_size)
			)
			y += tile_size.y
		x += tile_size.x
