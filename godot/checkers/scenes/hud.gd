extends Control
## In-game status text (scenes/hud.tscn): whose turn it is (with
## AI / jump-again suffixes and piece/move counts), the transient
## move message ("Red captured!"), and the network status line or
## the default controls hint. Positions mirror the old Rust
## renderer's status lines (turn at the top, message/hint under
## the board); every label's text and colours are editable in
## the scene. Labels ignore the mouse so board clicks pass
## through to the board scene.
##
## Refreshes from the core's query funcs on its
## board_changed / state_changed / message_changed /
## net_status_changed signals.

@export var hint_text: String = "Click a piece, then a highlighted square.    [Space] new game    [U] undo    [Esc] menu"

var core: Node = null

@onready var turn_label: Label = $TurnLabel
@onready var message_label: Label = $MessageLabel
@onready var hint_label: Label = $HintLabel


func bind_core(new_core: Node) -> void:
	core = new_core
	core.board_changed.connect(refresh)
	core.state_changed.connect(_on_state_changed)
	core.message_changed.connect(_on_message_or_net_changed)
	core.net_status_changed.connect(_on_message_or_net_changed)
	refresh()


func _on_state_changed(_state: String) -> void:
	refresh()


func _on_message_or_net_changed(_text: String) -> void:
	refresh()


func refresh() -> void:
	if core == null:
		return
	_refresh_turn_label()
	_refresh_message_label()
	_refresh_hint_label()


func _refresh_turn_label() -> void:
	var current := String(core.get_current_color())
	var suffix := ""
	if (current == "red" and String(core.get_red_type()) == "ai") or (current == "black" and String(core.get_black_type()) == "ai"):
		suffix = " (AI)"
	var middle := " — jump again!" if bool(core.must_jump_again()) else ""
	var red_count: int = core.get_piece_count("red")
	var black_count: int = core.get_piece_count("black")
	var moves: int = core.get_moves_made()
	turn_label.text = "Turn: %s%s%s    Red pieces: %d    Black pieces: %d    Moves: %d" % [current.capitalize(), suffix, middle, red_count, black_count, moves]


func _refresh_message_label() -> void:
	var text := String(core.get_message())
	message_label.text = text
	message_label.visible = not text.is_empty()


func _refresh_hint_label() -> void:
	var net_status := String(core.get_net_status())
	hint_label.text = net_status if not net_status.is_empty() else hint_text
