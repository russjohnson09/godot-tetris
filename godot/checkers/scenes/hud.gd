extends Control
## In-game status text (scenes/hud.tscn): whose turn it is (with
## AI / jump-again suffixes and piece/move counts), the transient
## move message ("Light captured!"), and the network status line or
## the default controls hint. Positions mirror the old Rust
## renderer's status lines (turn at the top, message/hint under
## the board); every label's text and colours are editable in
## the scene. Labels ignore the mouse so board clicks pass
## through to the board scene.
##
## The top-right Main menu button is the touch/desktop way back
## to the start menu during a game (previously only the Esc/Q
## keys on the board scene did this, which touch devices cannot
## press). It deliberately mirrors Esc: a local game returns to
## the menu, while a networked game quits instead of stranding
## the peer mid-game, so its label switches to "Quit game" then.
## Android's back button reaches the same handler via main.gd.
##
## Refreshes from the core's query funcs on its
## board_changed / state_changed / message_changed /
## net_status_changed signals.

@export var hint_text: String = "Click a piece, then a highlighted square.    [Space] new game    [U] undo    [Esc / Main menu button] menu"

var core: Node = null

@onready var turn_label: Label = $TurnLabel
@onready var message_label: Label = $MessageLabel
@onready var hint_label: Label = $HintLabel
@onready var menu_button: Button = $MenuButton


func _ready() -> void:
	menu_button.pressed.connect(request_exit_to_menu)


func bind_core(new_core: Node) -> void:
	core = new_core
	core.board_changed.connect(refresh)
	core.state_changed.connect(_on_state_changed)
	core.message_changed.connect(_on_message_or_net_changed)
	core.net_status_changed.connect(_on_message_or_net_changed)
	refresh()


## Leave the current game for the start menu (local games) or
## quit the app (networked games still in progress, matching
## Esc/Q on the board scene; the game-over scene's Menu button
## differs because that game is finished, so it returns to the
## menu and ends the connection). Called by the HUD button and
## by main.gd for the Android back button / ui_cancel action.
## Returns true on success; on failure shows an error message
## in the HUD and returns false.
func request_exit_to_menu() -> bool:
	if core == null:
		_show_error("Error: cannot return to menu (core missing)")
		return false
	if bool(core.is_network_game()):
		core.quit_game()
		return true
	var ok: bool = bool(core.return_to_menu())
	if not ok or String(core.get_app_state()) != "menu":
		_show_error("Error: failed to return to menu")
		return false
	return true


func _show_error(msg: String) -> void:
	push_error(msg)
	message_label.text = msg
	message_label.visible = true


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
	_refresh_menu_button()


func _refresh_menu_button() -> void:
	# Label/tooltip say what the button will actually do:
	# returning to the menu mid-network-game would strand the
	# peer, so networked games quit (as Esc/Q always have).
	if bool(core.is_network_game()):
		menu_button.text = "Quit game"
		menu_button.tooltip_text = "Leave this online game and quit (Esc)"
	else:
		menu_button.text = "Main menu"
		menu_button.tooltip_text = "Return to the main menu (Esc)"


func _refresh_turn_label() -> void:
	var current := String(core.get_current_color())
	var suffix := ""
	if (current == "light" and String(core.get_light_type()) == "ai") or (current == "dark" and String(core.get_dark_type()) == "ai"):
		suffix = " (AI)"
	var middle := " — jump again!" if bool(core.must_jump_again()) else ""
	var light_count: int = core.get_piece_count("light")
	var dark_count: int = core.get_piece_count("dark")
	var moves: int = core.get_moves_made()
	# Compact wording: the full "Light pieces:" phrasing overflowed
	# the label's 512px box and drew underneath the Main menu
	# button at the top right.
	turn_label.text = "Turn: %s%s%s    Light: %d    Dark: %d    Moves: %d" % [current.capitalize(), suffix, middle, light_count, dark_count, moves]


func _refresh_message_label() -> void:
	var text := String(core.get_message())
	message_label.text = text
	message_label.visible = not text.is_empty()


func _refresh_hint_label() -> void:
	var net_status := String(core.get_net_status())
	hint_label.text = net_status if not net_status.is_empty() else hint_text
