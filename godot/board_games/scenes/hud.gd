extends Control
## In-game status text and menu buttons (scenes/hud.tscn). The
## turn label (with AI / jump-again suffixes and piece/move
## counts) sits in a bar above the board; the transient move
## message ("Light captured!") and the network status line or
## default controls hint sit in a bar below it. A sidebar on the
## right holds the menu buttons: "Main menu" back to the checkers
## start menu and "Game select" straight back to the board-games
## picker. main.gd sizes the board to fill the vertical space
## between the bars and the horizontal space left of the sidebar,
## and calls apply_layout() with the three regions whenever the
## viewport size or safe-area insets change, so nothing here is
## positioned by the scene's design-time offsets. Labels ignore
## the mouse so board clicks pass through to the board scene.
##
## The Main menu button is the touch/desktop way back to the
## start menu during a game (previously only the Esc/Q keys on
## the board scene did this, which touch devices cannot press).
## It deliberately mirrors Esc: a local game returns to the menu,
## while a networked game quits instead of stranding the peer
## mid-game, so its label switches to "Quit game" then. The Game
## select button instead ends the session in place — dropping a
## live networked connection is the same peer-facing outcome as
## quitting (the peer sees a disconnect either way) — and then
## switches straight to res://game_select.tscn. Android's back
## button reaches the same handler via main.gd.
##
## Refreshes from the core's query funcs on its
## board_changed / state_changed / message_changed /
## net_status_changed signals.

@export var hint_text: String = "Click a piece, then a highlighted square.    [Space] new game    [U] undo    [Esc / Main menu button] menu"

## Touch UI (Android/iOS or any touchscreen host): fonts scale by
## TOUCH_FONT_SCALE and sidebar buttons grow to TOUCH_BUTTON_HEIGHT
## so they stay finger-sized, mirroring klondike's touch UI.
const TOUCH_FONT_SCALE := 2.0
const BUTTON_HEIGHT := 48.0
const TOUCH_BUTTON_HEIGHT := 120.0
const BUTTON_GAP := 12.0
const TOUCH_BUTTON_GAP := 24.0

## Design-time font sizes from hud.tscn; apply_layout() multiplies
## them by the touch scale on touch hosts.
const TURN_FONT_SIZE := 24
const MESSAGE_FONT_SIZE := 26
const HINT_FONT_SIZE := 20
const BUTTON_FONT_SIZE := 20

var core: Node = null

@onready var turn_label: Label = $TurnLabel
@onready var message_label: Label = $MessageLabel
@onready var hint_label: Label = $HintLabel
@onready var menu_button: Button = $MenuButton
@onready var game_select_button: Button = $GameSelectButton


func _ready() -> void:
	menu_button.pressed.connect(request_exit_to_menu)
	game_select_button.pressed.connect(request_exit_to_game_select)


func bind_core(new_core: Node) -> void:
	core = new_core
	core.board_changed.connect(refresh)
	core.state_changed.connect(_on_state_changed)
	core.message_changed.connect(_on_message_or_net_changed)
	core.net_status_changed.connect(_on_message_or_net_changed)
	refresh()


## Position every control into the regions main.gd computes for
## the current viewport size and safe-area insets: the turn label
## across the top bar, message and hint stacked in the bottom bar,
## and the menu buttons stacked at the top of the right sidebar.
## On touch hosts the fonts and button heights scale up so the
## buttons stay tappable.
func apply_layout(top_rect: Rect2, bottom_rect: Rect2, sidebar_rect: Rect2, touch: bool) -> void:
	var font_scale := TOUCH_FONT_SCALE if touch else 1.0
	turn_label.add_theme_font_size_override("font_size", int(TURN_FONT_SIZE * font_scale))
	message_label.add_theme_font_size_override("font_size", int(MESSAGE_FONT_SIZE * font_scale))
	hint_label.add_theme_font_size_override("font_size", int(HINT_FONT_SIZE * font_scale))
	menu_button.add_theme_font_size_override("font_size", int(BUTTON_FONT_SIZE * font_scale))
	game_select_button.add_theme_font_size_override("font_size", int(BUTTON_FONT_SIZE * font_scale))

	turn_label.position = top_rect.position
	turn_label.size = top_rect.size
	var half_bottom := bottom_rect.size.y / 2.0
	message_label.position = bottom_rect.position
	message_label.size = Vector2(bottom_rect.size.x, half_bottom)
	hint_label.position = bottom_rect.position + Vector2(0.0, half_bottom)
	hint_label.size = Vector2(bottom_rect.size.x, half_bottom)

	var button_height := TOUCH_BUTTON_HEIGHT if touch else BUTTON_HEIGHT
	var button_gap := TOUCH_BUTTON_GAP if touch else BUTTON_GAP
	menu_button.position = sidebar_rect.position
	menu_button.size = Vector2(sidebar_rect.size.x, button_height)
	game_select_button.position = sidebar_rect.position + Vector2(0.0, button_height + button_gap)
	game_select_button.size = Vector2(sidebar_rect.size.x, button_height)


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


## Leave the current game straight for the board-games picker
## (res://game_select.tscn), skipping the checkers start menu.
## The session is ended in place first — for a networked game
## still in progress dropping the connection strands the peer
## exactly as the Esc quit does (the peer sees a disconnect
## either way), so unlike the Main menu button this never needs
## to close the whole app. Returns true on success; on failure
## shows an error message in the HUD and returns false.
func request_exit_to_game_select() -> bool:
	if core == null:
		_show_error("Error: cannot return to game select (core missing)")
		return false
	var ok: bool = bool(core.return_to_menu())
	if not ok or String(core.get_app_state()) != "menu":
		_show_error("Error: failed to leave the game")
		return false
	get_tree().change_scene_to_file("res://game_select.tscn")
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
	# the label's box and drew underneath the sidebar buttons.
	turn_label.text = "Turn: %s%s%s    Light: %d    Dark: %d    Moves: %d" % [current.capitalize(), suffix, middle, light_count, dark_count, moves]


func _refresh_message_label() -> void:
	var text := String(core.get_message())
	message_label.text = text
	message_label.visible = not text.is_empty()


func _refresh_hint_label() -> void:
	var net_status := String(core.get_net_status())
	hint_label.text = net_status if not net_status.is_empty() else hint_text
