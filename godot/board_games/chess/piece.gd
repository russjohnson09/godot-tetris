@tool
extends Sprite2D
## One chess piece on the board: a Sprite2D whose texture,
## position and scale are set by chess/board_view.gd whenever the
## core's board state changes. `logical_square` records the
## (file, rank) square the piece sits on so the view can tell
## pieces apart when syncing.

## Logical (file, rank) square this piece occupies; (-1, -1)
## before the first setup().
var logical_square := Vector2i(-1, -1)


## Place the piece: `square` is the logical square, `center` its
## display-space pixel center, and `size` the on-screen edge
## length in pixels (matches the old draw_texture_rect sizing).
func setup(square: Vector2i, piece_texture: Texture2D, center: Vector2, size: float) -> void:
	logical_square = square
	texture = piece_texture
	position = center
	if piece_texture == null:
		return
	# Stretch to the cell-fraction square exactly like the old
	# draw_texture_rect did (textures are square PNGs, so this
	# is a uniform scale in practice).
	scale = Vector2(size / piece_texture.get_width(), size / piece_texture.get_height())
