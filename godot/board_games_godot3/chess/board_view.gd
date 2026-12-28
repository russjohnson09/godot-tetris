tool
extends Node2D
## The chess board as its own scene (chess/board_view.tscn,
## instanced by chess/board.tscn): draws the 8x8 squares and the
## last-move / destination / selection / hover highlights, and
## keeps one chess/piece.tscn sprite node per occupied square
## (the CC0 Little Chess piece
## PNGs under res://assets/textures/chess/, see
## docs/assets/used/LITTLE_CHESS.MD). All colours and the cell size
## are @exports; the board's position is set by the parent scene.
##
## This scene owns board input: mouse clicks are converted from
## display squares to logical (file, rank) squares — flipped when
## the human plays Black — and forwarded to the Rust core's
## click_square(). Rules, selection legality, promotion choices
## and AI-paced moves stay in Rust; the core's board_changed
## signal makes this scene redraw. The instanced
## chess/promotion_popup.tscn child covers the core's
## promotion_pending signal so pawn promotion works when this
## scene runs standalone too. A little logic is deliberately
## duplicated here (hover ownership, flipping) so the scene stays
## self-contained and restylable.
##
## Keyboard shortcuts of the playing state also live here:
## U = undo, Esc/Q = menu, matching the checkers board.
##
## The script is @tool: in the editor (no bound core) it draws
## the squares plus a static start-position preview so the
## layout and piece art can be reviewed without running the
## game; all input is inert there (every handler returns early
## on core == null).
##
## The scene is self-contained like klondike's board.tscn: it
## carries its own ChessCore and SoundPlayer children (bind_core
## wires both). Run standalone
## (board_view.tscn opened directly) it binds that core and
## defaults to a human-White vs AI-Black game; when instanced
## inside chess/board.tscn the coordinator binds the same core
## node first, so the deferred check sees core != null and
## leaves the menu state alone.

export var cell_size: float = 80.0 setget _set_cell_size
func _set_cell_size(value):
	cell_size = value
	if is_node_ready():
		_sync_pieces()
	update()
## Optional full-board texture. When set it replaces the flat
## light/dark square colours; all highlights still draw on top.
export var board_texture: Texture = preload("res://assets/textures/checker_board_littlechess.png") setget _set_board_texture
func _set_board_texture(value):
	board_texture = value
	update()
export var light_square_color: Color = Color(0.933, 0.839, 0.686)
export var dark_square_color: Color = Color(0.478, 0.31, 0.188)
## Last-move highlight: a translucent teal fill + border on the
## source and destination squares of the most recent move.
export var last_move_color: Color = Color(0.15, 0.75, 0.85, 0.35)
export var last_move_border_color: Color = Color(0.08, 0.62, 0.72, 0.95)
export var last_move_border_width: float = 3.0
export var last_move_inset: float = 3.0
export var selected_color: Color = Color(1.0, 0.784, 0.157)
export var destination_color: Color = Color(1.0, 0.863, 0.353)
export var capture_color: Color = Color(1.0, 0.353, 0.196)
export var hover_color: Color = Color.white
export var destination_dot_radius: float = 8.0
export var selection_ring_width: float = 4.0
## Piece sprites are drawn at this fraction of the cell size.
export var piece_scale: float = 0.92 setget _set_piece_scale
func _set_piece_scale(value):
	piece_scale = value
	if is_node_ready():
		_sync_pieces()

const BOARD_SIZE = 8

## Piece kinds on the back rank, file order a..h — used only for
## the editor preview position (see _preview_piece_name).
const PREVIEW_BACK_RANK = ["rook", "knight", "bishop", "queen", "king", "bishop", "knight", "rook"]

## One sprite node per piece, keyed by logical (file, rank)
## square. Populated by _sync_pieces() — children of this node,
## not saved in board.tscn.
const PIECE_SCENE = preload("res://chess/piece.tscn")

## Piece textures keyed by the core's `get_piece_name` strings.
const PIECE_TEXTURES = {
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
onready var sound_player: Node = $SoundPlayer
onready var promotion_popup: CanvasLayer = $PromotionPopup
onready var queen_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/QueenButton
onready var rook_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/RookButton
onready var bishop_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/BishopButton
onready var knight_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/KnightButton
onready var cancel_promotion_button: Button = $PromotionPopup/Center/Panel/VBox/CancelButton
var hover_display: Vector2 = Vector2(-1, -1)
var _piece_nodes := {}


func _ready() -> void:
	_sync_pieces()
	queen_button.connect("pressed", self, "_on_promotion_chosen", ["queen"])
	rook_button.connect("pressed", self, "_on_promotion_chosen", ["rook"])
	bishop_button.connect("pressed", self, "_on_promotion_chosen", ["bishop"])
	knight_button.connect("pressed", self, "_on_promotion_chosen", ["knight"])
	cancel_promotion_button.connect("pressed", self, "_on_promotion_cancelled")
	if not Engine.editor_hint:
		# Deferred so a parent scene's _ready (which runs after
		# this one) gets to bind_core() first.
		call_deferred("_auto_start_if_standalone")


## Standalone-run bootstrap: board_view.tscn carries its own
## ChessCore child; when nothing else bound a core (i.e. the
## scene is not inside chess/board.tscn), bind it and start the
## default game — human White vs AI Black at Casual (level 2,
## matching the start menu's default selection).
##
## `own_core` is typed `ChessCore` (extensions are assumed built
## — see AGENTS.md), so `start_game` gets real argument checking.
## The start_game signature (godot/board_games_godot3/rust/src/chess.rs);
## mode/human_side are the Rust GameMode/HumanSide enums exchanged
## as int discriminants — pass the ChessCore.GAME_MODE_*/
## HUMAN_SIDE_* class constants, anything else is a call error:
##   start_game(mode, human_side, difficulty)
##   mode         GAME_MODE_AI = human vs the chess_core AI,
##                GAME_MODE_HUMAN = two local players
##   human_side   HUMAN_SIDE_WHITE/HUMAN_SIDE_BLACK — the human's
##                colour in AI mode (board flips so the human is
##                at the bottom); ignored in two-player mode
##   difficulty   AI level 1-5 (Novice..Master), clamped
func _auto_start_if_standalone() -> void:
	if Engine.editor_hint or core != null:
		return
	var own_core: Node = get_node_or_null("ChessCore")
	if own_core == null:
		return
	bind_core(own_core)
	if str(own_core.get_app_state()) == "menu":
		#own_core.start_game(core.game_mode_ai(), core.human_side_white(), 2)
		#own_core.start_game(core.game_mode_ai(), core.human_side_white(), 1)
		own_core.start_game(core.game_mode_human(), core.human_side_white(), 1)


func bind_core(new_core: Node) -> void:
	core = new_core
	# Deferred: board_changed fires from inside a Rust core call, and
	# refresh() -> _sync_pieces() re-enters the core (gdnative 0.11
	# rejects re-entrant &mut borrows), so apply it on the next frame.
	core.connect("board_changed", self, "_on_board_changed_deferred")
	core.connect("state_changed", self, "_on_state_changed")
	core.connect("promotion_pending", self, "_on_promotion_pending")
	if sound_player != null:
		sound_player.bind_core(new_core)
	refresh()


func _on_board_changed_deferred() -> void:
	call_deferred("refresh")


func _on_state_changed(_state: String) -> void:
	promotion_popup.visible = false
	# Deferred like board_changed: state_changed fires from inside a
	# Rust core call, and refresh() re-enters the core (gdnative
	# 0.11 rejects re-entrant &mut borrows).
	call_deferred("refresh")


func _on_promotion_pending() -> void:
	promotion_popup.visible = true


func _on_promotion_chosen(kind: String) -> void:
	if core == null:
		return
	core.choose_promotion(kind)
	promotion_popup.visible = false


func _on_promotion_cancelled() -> void:
	if core == null:
		return
	core.cancel_promotion()
	promotion_popup.visible = false


func refresh() -> void:
	_sync_pieces()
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


func _draw() -> void:
	_draw_squares()
	if core == null:
		return
	# Last move first, so destination markers, the selection ring
	# and hover (all transient, about-to-change states) draw on top
	# of it; piece nodes are children, so they always draw above
	# every highlight.
	_draw_last_move()
	_draw_destinations()
	_draw_selection()
	_draw_hover()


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


func _draw_destinations() -> void:
	var count: int = core.get_destination_count()
	for i in range(count):
		_draw_destination(core.get_destination(i))


func _draw_destination(dest: Dictionary) -> void:
	if dest.empty():
		return
	var logical := Vector2(int(dest.get("to_file", -1)), int(dest.get("to_rank", -1)))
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
	var center := _cell_center(_display_from_logical(Vector2(file, rank)))
	var radius := cell_size / 2.0 - 3.0
	draw_arc(center, radius, 0.0, TAU, 48, selected_color, selection_ring_width)


func _draw_hover() -> void:
	if hover_display.x < 0 or core == null:
		return
	var logical := _logical_from_display(hover_display)
	var name := str(core.get_piece_name(int(logical.x), int(logical.y)))
	if name.empty():
		return
	var center := _cell_center(hover_display)
	var radius := cell_size * 0.5 * piece_scale + 6.0
	draw_arc(center, radius, 0.0, TAU, 48, hover_color, 3.0)


## Piece name for the editor preview: the standard start
## position (White on ranks 1-2 = logical ranks 7-6, Black on
## ranks 7-8 = logical ranks 1-0). "" off the preview squares.
func _preview_piece_name(file: int, rank: int) -> String:
	if rank == 6 or rank == 1:
		return ("white" if rank == 6 else "black") + "_pawn"
	if rank == 7 or rank == 0:
		var side := "white" if rank == 7 else "black"
		return "%s_%s" % [side, PREVIEW_BACK_RANK[file]]
	return ""


## Piece name for square (file, rank): the core's piece when
## bound, the static start position under @tool with no core,
## "" otherwise.
func _piece_name_at(file: int, rank: int) -> String:
	if core != null:
		return str(core.get_piece_name(int(file), int(rank)))
	if Engine.editor_hint:
		return _preview_piece_name(file, rank)
	return ""


## Reconcile the piece sprite nodes with the current board:
## spawn nodes for newly occupied squares, update texture and
## position for survivors (flip/cell-size changes move them),
## and free nodes whose square was vacated.
func _sync_pieces() -> void:
	var wanted := {}
	for file in range(BOARD_SIZE):
		for rank in range(BOARD_SIZE):
			var texture: Texture = PIECE_TEXTURES.get(_piece_name_at(file, rank))
			if texture != null:
				wanted[Vector2(file, rank)] = texture
	for square in _piece_nodes.keys():
		if not wanted.has(square):
			_piece_nodes[square].queue_free()
			_piece_nodes.erase(square)
	var size := cell_size * piece_scale
	for square in wanted:
		var piece = _piece_nodes.get(square)
		if piece == null or not is_instance_valid(piece):
			piece = PIECE_SCENE.instance()
			add_child(piece)
			_piece_nodes[square] = piece
		piece.setup(square, wanted[square], _cell_center(_display_from_logical(square)), size)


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
	if _core_bool(core.is_promotion_pending()):
		return
	# Prefer the event's own position (works headless and in tests,
	# where get_global_mouse_position() stays at its default); fall
	# back to the live mouse for real hover-driven clicks.
	var screen := button.global_position
	if screen == Vector2.ZERO:
		screen = get_global_mouse_position()
	var display := _display_from_local(to_local(screen))
	if display.x < 0:
		return
	var logical := _logical_from_display(display)
	core.click_square(int(logical.x), int(logical.y))


func _handle_key(key_event: InputEventKey) -> void:
	if not key_event.pressed or key_event.echo:
		return
	if str(core.get_app_state()) != "playing":
		return
	if _core_bool(core.is_promotion_pending()):
		# Only Esc/Q is live while the promotion popup is up —
		# it cancels the pending move like the popup's Cancel.
		if key_event.scancode == KEY_ESCAPE or key_event.scancode == KEY_Q:
			_on_promotion_cancelled()
			get_viewport().set_input_as_handled()
		return
	match key_event.scancode:
		KEY_ESCAPE, KEY_Q:
			core.return_to_menu()
			get_viewport().set_input_as_handled()
		KEY_U:
			core.undo_move()
			get_viewport().set_input_as_handled()

## bool() fails on null in Godot 3; the core's GDNative script may not
## be attached when the view refreshes (tool mode, or the parent's
## _ready), so treat an unanswered query as false instead of erroring.
func _core_bool(value) -> bool:
	return value != null and bool(value)
