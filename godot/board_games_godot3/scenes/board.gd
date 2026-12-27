extends Node2D
## The checkers board as its own configurable scene object
## (scenes/board.tscn): draws the 8x8 squares, last-move /
## destination / selection / hover highlights, and one CheckerPiece instance
## (scenes/piece.tscn) per occupied square. All colours and the
## cell size are @exports; the board's position and cell size are
## set at runtime by main.gd's layout, which scales the board to
## fill the vertical space between the HUD's top/bottom bars.
##
## This scene owns board input: mouse clicks are converted from
## display squares to logical (file, rank) squares -- flipped
## when the local player is Dark -- and forwarded to the Rust
## core's click_square(). Rules, selection legality and AI-paced
## hops stay in Rust; the core's board_changed signal makes this
## scene rebuild its piece instances and redraw. A little logic
## is deliberately duplicated here (hover ownership, flipping)
## so the scene stays self-contained and restylable.
##
## Keyboard shortcuts of the playing state also live here:
## Space = new local game, Esc/Q = menu (quit when
## networked), matching the previous Rust input handling.

export var cell_size: float = 64.0 setget _set_cell_size
func _set_cell_size(value):
	cell_size = value
	update()
## Optional full-board texture (assets/textures/checker_board_*.png,
## CC0 VerzatileDev pack — docs/assets/used/CHECKERS_VERZATILEDEV.MD).
## When set it replaces the flat light/dark square colours; all
## highlights still draw on top.
export var board_texture: Texture = null setget _set_board_texture
func _set_board_texture(value):
	board_texture = value
	update()
export var light_square_color: Color = Color(0.933, 0.839, 0.686) setget _set_light_square_color
func _set_light_square_color(value):
	light_square_color = value
	update()
export var dark_square_color: Color = Color(0.478, 0.31, 0.188) setget _set_dark_square_color
func _set_dark_square_color(value):
	dark_square_color = value
	update()
## Last-move highlight: a translucent teal fill + border on the
## source and destination squares of the most recent hop, so it
## reads on both light and dark squares and stays distinct from
## the gold selection ring and the destination dots/rings.
export var last_move_color: Color = Color(0.15, 0.75, 0.85, 0.35)
export var last_move_border_color: Color = Color(0.08, 0.62, 0.72, 0.95)
export var last_move_border_width: float = 3.0
export var last_move_inset: float = 3.0
export var selected_color: Color = Color(1.0, 0.784, 0.157)
export var destination_color: Color = Color(1.0, 0.863, 0.353)
export var jump_color: Color = Color(1.0, 0.353, 0.196)
export var hover_color: Color = Color.white
export var destination_dot_radius: float = 8.0
export var selection_ring_width: float = 4.0
export var piece_scene: PackedScene

const BOARD_SIZE = 8

var core: Node = null
var hover_display: Vector2 = Vector2(-1, -1)

onready var pieces_node: Node2D = $Pieces


func _ready() -> void:
	if piece_scene == null:
		piece_scene = preload("res://scenes/piece.tscn")


func bind_core(new_core: Node) -> void:
	core = new_core
	# Deferred: these fire from inside a Rust core call, and refresh()
	# -> _rebuild_pieces() re-enters the core (gdnative 0.11 rejects
	# re-entrant borrows), which would drop the pieces. Run next idle.
	core.connect("board_changed", self, "_on_board_changed_deferred")
	core.connect("state_changed", self, "_on_state_changed_deferred")
	refresh()


func _on_board_changed_deferred() -> void:
	call_deferred("refresh")


func _on_state_changed_deferred(_state: String) -> void:
	call_deferred("refresh")


func refresh() -> void:
	if core == null:
		update()
		return
	_rebuild_pieces()
	update()


func _is_flipped() -> bool:
	return core != null and _core_bool(core.is_board_flipped())


func _display_from_logical(logical: Vector2) -> Vector2:
	if _is_flipped():
		return Vector2(BOARD_SIZE - 1 - logical.x, BOARD_SIZE - 1 - logical.y)
	return logical


func _logical_from_display(display: Vector2) -> Vector2:
	return _display_from_logical(display)


func _cell_center(display: Vector2) -> Vector2:
	var half := cell_size / 2.0
	return Vector2(display.x * cell_size + half, display.y * cell_size + half)


func _display_from_local(local: Vector2) -> Vector2:
	var file := int(floor(local.x / cell_size))
	var rank := int(floor(local.y / cell_size))
	if file < 0 or rank < 0 or file >= BOARD_SIZE or rank >= BOARD_SIZE:
		return Vector2(-1, -1)
	return Vector2(file, rank)


func _rebuild_pieces() -> void:
	for child in pieces_node.get_children():
		pieces_node.remove_child(child)
		child.free()
	for file in range(BOARD_SIZE):
		for rank in range(BOARD_SIZE):
			_add_piece(file, rank)


func _add_piece(file: int, rank: int) -> void:
	var code = _core_int(core.get_piece_code(file, rank))
	if code == 0:
		return
	var piece: Node2D = piece_scene.instance() as Node2D
	pieces_node.add_child(piece)
	piece.position = _cell_center(_display_from_logical(Vector2(file, rank)))
	piece.set("radius", cell_size * 0.375)
	var role: String = "light" if code <= 2 else "dark"
	piece.call("setup", role, code == 2 or code == 4)


func _draw() -> void:
	_draw_squares()
	if core == null:
		return
	# Last move first, so destination dots, the selection ring
	# and hover (all transient, about-to-change states) draw on
	# top of it; mid-multi-jump the source square is also the
	# selected square, and the selection ring must win there.
	_draw_last_move()
	_draw_destinations()
	_draw_selection()
	_draw_hover()


## Highlight the source and destination squares of the most
## recent hop (logical squares from the core, flipped for a
## Dark-side view like every other board drawing here).
func _draw_last_move() -> void:
	if not _core_bool(core.has_last_move()):
		return
	var from := Vector2(int(core.get_last_move_from_file()), int(core.get_last_move_from_rank()))
	var to := Vector2(int(core.get_last_move_to_file()), int(core.get_last_move_to_rank()))
	_draw_last_move_square(from)
	if to != from:
		_draw_last_move_square(to)


func _draw_last_move_square(logical: Vector2) -> void:
	if logical.x < 0 or logical.y < 0 or logical.x >= BOARD_SIZE or logical.y >= BOARD_SIZE:
		return
	var display := _display_from_logical(logical)
	var inset := Vector2(last_move_inset, last_move_inset)
	var rect := Rect2(
		Vector2(display.x * cell_size, display.y * cell_size) + inset,
		Vector2(cell_size, cell_size) - inset * 2.0)
	draw_rect(rect, last_move_color)
	draw_rect(rect, last_move_border_color, false, last_move_border_width)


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


func _draw_destinations() -> void:
	var count = _core_int(core.get_destination_count())
	for i in range(count):
		_draw_destination(core.get_destination(i))


func _draw_destination(dest: Dictionary) -> void:
	if dest.empty():
		return
	var logical := Vector2(int(dest.get("file", -1)), int(dest.get("rank", -1)))
	var center := _cell_center(_display_from_logical(logical))
	if bool(dest.get("is_jump", false)):
		draw_arc(center, cell_size * 0.4375, 0.0, TAU, 48, jump_color, 4.0)
	else:
		draw_circle(center, destination_dot_radius, destination_color)


func _draw_selection() -> void:
	var file = _core_int(core.get_selected_file())
	var rank = _core_int(core.get_selected_rank())
	if file < 0 or rank < 0:
		return
	var center := _cell_center(_display_from_logical(Vector2(file, rank)))
	var radius := cell_size / 2.0 - 3.0
	draw_arc(center, radius, 0.0, TAU, 48, selected_color, selection_ring_width)


func _code_role(code: int) -> String:
	if code == 1 or code == 2:
		return "light"
	if code == 3 or code == 4:
		return "dark"
	return ""


func _draw_hover() -> void:
	if hover_display.x < 0 or core == null:
		return
	var logical := _logical_from_display(hover_display)
	var code = _core_int(core.get_piece_code(logical.x, logical.y))
	if code == 0 or _code_role(code) != str(core.get_current_color()):
		return
	var center := _cell_center(hover_display)
	var radius := cell_size * 0.375 + 6.0
	draw_arc(center, radius, 0.0, TAU, 48, hover_color, 3.0)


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
		update()


func _handle_mouse_button(button: InputEventMouseButton) -> void:
	if not button.pressed or button.button_index != BUTTON_LEFT:
		return
	if _core_bool(core.is_popup_open()):
		return
	var display := _display_from_local(to_local(get_global_mouse_position()))
	if display.x < 0:
		return
	var logical := _logical_from_display(display)
	core.click_square(int(logical.x), int(logical.y))
	refresh()


func _handle_key(key_event: InputEventKey) -> void:
	if not key_event.pressed or key_event.echo:
		return
	if str(core.get_app_state()) != "playing":
		return
	match key_event.scancode:
		KEY_ESCAPE, KEY_Q:
			if _core_bool(core.is_network_game()):
				core.quit_game()
			else:
				var ok: bool = _core_bool(core.return_to_menu())
				if not ok or str(core.get_app_state()) != "menu":
					_show_return_error()
		KEY_SPACE:
			if not _core_bool(core.is_network_game()):
				core.start_local_game()


func _show_return_error() -> void:
	var msg := "Error: failed to return to menu"
	push_error(msg)
	# Try to surface the error in the HUD if it is reachable;
	# otherwise fall back to a native alert.
	var hud_path := "../UiLayer/Hud"
	if has_node(hud_path):
		var hud := get_node(hud_path)
		if hud != null and hud.has_method("_show_error"):
			hud.call("_show_error", msg)
			return
	OS.alert(msg, "Checkers")

## bool() fails on null in Godot 3; a bound core's GDNative script may
## not be attached when refresh runs during the parent's _ready, so
## treat an unanswered query as false instead of erroring.
func _core_bool(value) -> bool:
	return value != null and bool(value)

## int() fails on null in Godot 3; a bound core's GDNative script may
## not be attached when refresh runs during the parent's _ready, so
## treat an unanswered query as 0 instead of erroring.
func _core_int(value) -> int:
	return 0 if value == null else int(value)
