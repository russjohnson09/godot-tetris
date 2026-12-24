extends Node2D
## The chess board as its own scene object (chess/board_view.gd,
## instanced by chess/board.tscn): draws the 8x8 squares, the
## last-move / destination / selection / hover highlights, and one
## textured sprite per occupied square (the CC0 Little Chess piece
## PNGs under res://assets/textures/chess/, see
## docs/assets/used/LITTLE_CHESS.MD). All colours and the cell size
## are @exports; the board's position is set by the parent scene.
##
## This scene owns board input: mouse clicks are converted from
## display squares to logical (file, rank) squares — flipped when
## the human plays Black — and forwarded to the Rust core's
## click_square(). Rules, selection legality, promotion choices
## and AI-paced moves stay in Rust; the core's board_changed
## signal makes this scene redraw. A little logic is deliberately
## duplicated here (hover ownership, flipping) so the scene stays
## self-contained and restylable.
##
## Keyboard shortcuts of the playing state also live here:
## U = undo, Esc/Q = menu, matching the checkers board.

@export var cell_size: float = 80.0:
	set(value):
		cell_size = value
		queue_redraw()
## Optional full-board texture. When set it replaces the flat
## light/dark square colours; all highlights still draw on top.
@export var board_texture: Texture2D = preload("res://assets/textures/checker_board_littlechess.png"):
	set(value):
		board_texture = value
		queue_redraw()
@export var light_square_color: Color = Color(0.933, 0.839, 0.686)
@export var dark_square_color: Color = Color(0.478, 0.31, 0.188)
## Last-move highlight: a translucent teal fill + border on the
## source and destination squares of the most recent move.
@export var last_move_color: Color = Color(0.15, 0.75, 0.85, 0.35)
@export var last_move_border_color: Color = Color(0.08, 0.62, 0.72, 0.95)
@export var last_move_border_width: float = 3.0
@export var last_move_inset: float = 3.0
@export var selected_color: Color = Color(1.0, 0.784, 0.157)
@export var destination_color: Color = Color(1.0, 0.863, 0.353)
@export var capture_color: Color = Color(1.0, 0.353, 0.196)
@export var hover_color: Color = Color.WHITE
@export var destination_dot_radius: float = 8.0
@export var selection_ring_width: float = 4.0
## Piece sprites are drawn at this fraction of the cell size.
@export var piece_scale: float = 0.92

const BOARD_SIZE := 8

## Piece textures keyed by the core's `get_piece_name` strings.
const PIECE_TEXTURES := {
	"white_pawn": preload("res://assets/textures/chess/white_pawn.png"),
	"white_knight": preload("res://assets/textures/chess/white_knight.png"),
	"white_bishop": preload("res://assets/textures/chess/white_bishop.png"),
	"white_rook": preload("res://assets/textures/chess/white_rook.png"),
	"white_queen": preload("res://assets/textures/chess/white_queen.png"),
	"white_king": preload("res://assets/textures/chess/white_king.png"),
	"black_pawn": preload("res://assets/textures/chess/black_pawn.png"),
	"black_knight": preload("res://assets/textures/chess/black_knight.png"),
	"black_bishop": preload("res://assets/textures/chess/black_bishop.png"),
	"black_rook": preload("res://assets/textures/chess/black_rook.png"),
	"black_queen": preload("res://assets/textures/chess/black_queen.png"),
	"black_king": preload("res://assets/textures/chess/black_king.png"),
}

var core: Node = null
var hover_display: Vector2i = Vector2i(-1, -1)


func bind_core(new_core: Node) -> void:
	core = new_core
	core.board_changed.connect(refresh)
	core.state_changed.connect(_on_state_changed)
	refresh()


func _on_state_changed(_state: String) -> void:
	refresh()


func refresh() -> void:
	if core == null:
		queue_redraw()
		return
	queue_redraw()


func _is_flipped() -> bool:
	return core != null and bool(core.is_board_flipped())


func _display_from_logical(logical: Vector2i) -> Vector2i:
	if _is_flipped():
		return Vector2i(BOARD_SIZE - 1 - logical.x, BOARD_SIZE - 1 - logical.y)
	return logical


func _logical_from_display(display: Vector2i) -> Vector2i:
	return _display_from_logical(display)


func _cell_center(display: Vector2i) -> Vector2:
	var half := cell_size / 2.0
	return Vector2(display.x * cell_size + half, display.y * cell_size + half)


func _display_from_local(local: Vector2) -> Vector2i:
	var file := int(floor(local.x / cell_size))
	var rank := int(floor(local.y / cell_size))
	if file < 0 or rank < 0 or file >= BOARD_SIZE or rank >= BOARD_SIZE:
		return Vector2i(-1, -1)
	return Vector2i(file, rank)


func _draw() -> void:
	_draw_squares()
	if core == null:
		return
	# Last move first, so destination markers, the selection ring
	# and hover (all transient, about-to-change states) draw on top
	# of it; pieces draw last so they sit above every highlight.
	_draw_last_move()
	_draw_destinations()
	_draw_selection()
	_draw_hover()
	_draw_pieces()


func _draw_squares() -> void:
	if board_texture != null:
		var board_rect := Rect2(0.0, 0.0, cell_size * BOARD_SIZE, cell_size * BOARD_SIZE)
		draw_texture_rect(board_texture, board_rect, false)
		return
	for file in range(BOARD_SIZE):
		for rank in range(BOARD_SIZE):
			var color := dark_square_color if (file + rank) % 2 == 1 else light_square_color
			var rect := Rect2(Vector2(file * cell_size, rank * cell_size), Vector2(cell_size, cell_size))
			draw_rect(rect, color)


func _draw_last_move() -> void:
	if not bool(core.has_last_move()):
		return
	var from := Vector2i(int(core.get_last_move_from_file()), int(core.get_last_move_from_rank()))
	var to := Vector2i(int(core.get_last_move_to_file()), int(core.get_last_move_to_rank()))
	_draw_last_move_square(from)
	if to != from:
		_draw_last_move_square(to)


func _draw_last_move_square(logical: Vector2i) -> void:
	if logical.x < 0 or logical.y < 0 or logical.x >= BOARD_SIZE or logical.y >= BOARD_SIZE:
		return
	var display := _display_from_logical(logical)
	var inset := Vector2(last_move_inset, last_move_inset)
	var rect := Rect2(
		Vector2(display.x * cell_size, display.y * cell_size) + inset,
		Vector2(cell_size, cell_size) - inset * 2.0)
	draw_rect(rect, last_move_color)
	draw_rect(rect, last_move_border_color, false, last_move_border_width)


func _draw_destinations() -> void:
	var count: int = core.get_destination_count()
	for i in range(count):
		_draw_destination(core.get_destination(i))


func _draw_destination(dest: Dictionary) -> void:
	if dest.is_empty():
		return
	var logical := Vector2i(int(dest.get("to_file", -1)), int(dest.get("to_rank", -1)))
	var center := _cell_center(_display_from_logical(logical))
	if bool(dest.get("is_capture", false)):
		draw_arc(center, cell_size * 0.4375, 0.0, TAU, 48, capture_color, 4.0)
	else:
		draw_circle(center, destination_dot_radius, destination_color)


func _draw_selection() -> void:
	var file: int = core.get_selected_file()
	var rank: int = core.get_selected_rank()
	if file < 0 or rank < 0:
		return
	var center := _cell_center(_display_from_logical(Vector2i(file, rank)))
	var radius := cell_size / 2.0 - 3.0
	draw_arc(center, radius, 0.0, TAU, 48, selected_color, selection_ring_width)


func _draw_hover() -> void:
	if hover_display.x < 0 or core == null:
		return
	var logical := _logical_from_display(hover_display)
	var name := String(core.get_piece_name(logical.x, logical.y))
	if name.is_empty():
		return
	var center := _cell_center(hover_display)
	var radius := cell_size * 0.5 * piece_scale + 6.0
	draw_arc(center, radius, 0.0, TAU, 48, hover_color, 3.0)


func _draw_pieces() -> void:
	for file in range(BOARD_SIZE):
		for rank in range(BOARD_SIZE):
			var name := String(core.get_piece_name(file, rank))
			if name.is_empty():
				continue
			var texture: Texture2D = PIECE_TEXTURES.get(name)
			if texture == null:
				continue
			var display := _display_from_logical(Vector2i(file, rank))
			var size := cell_size * piece_scale
			var top_left := _cell_center(display) - Vector2(size, size) / 2.0
			draw_texture_rect(texture, Rect2(top_left, Vector2(size, size)), false)


func _unhandled_input(event: InputEvent) -> void:
	if core == null or not visible:
		return
	if event is InputEventMouseMotion:
		_update_hover()
	elif event is InputEventMouseButton:
		_handle_mouse_button(event as InputEventMouseButton)
	elif event is InputEventKey:
		_handle_key(event as InputEventKey)


func _update_hover() -> void:
	var display := _display_from_local(to_local(get_global_mouse_position()))
	if display != hover_display:
		hover_display = display
		queue_redraw()


func _handle_mouse_button(button: InputEventMouseButton) -> void:
	if not button.pressed or button.button_index != MOUSE_BUTTON_LEFT:
		return
	if bool(core.is_promotion_pending()):
		return
	var display := _display_from_local(to_local(get_global_mouse_position()))
	if display.x < 0:
		return
	var logical := _logical_from_display(display)
	core.click_square(logical.x, logical.y)


func _handle_key(key_event: InputEventKey) -> void:
	if not key_event.pressed or key_event.echo:
		return
	if String(core.get_app_state()) != "playing" or bool(core.is_promotion_pending()):
		return
	match key_event.keycode:
		KEY_ESCAPE, KEY_Q:
			core.return_to_menu()
			get_viewport().set_input_as_handled()
		KEY_U:
			core.undo_move()
			get_viewport().set_input_as_handled()
