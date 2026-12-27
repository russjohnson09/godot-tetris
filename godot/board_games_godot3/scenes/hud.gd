extends Control
## In-game status text and menu buttons (scenes/hud.tscn), all in
## a VBoxContainer sidebar on the right of the board: the turn
## details (with AI / jump-again suffixes and piece/move counts),
## the transient move message ("Light captured!"), the New game /
## Main menu / Game select buttons, and the instructions line
## (replaced by the network status while online). main.gd sizes
## the board to fill the vertical space left of the sidebar and
## calls apply_layout() with the sidebar region whenever the
## viewport size or safe-area insets change, so nothing here is
## positioned by the scene's design-time offsets. Labels ignore
## the mouse so board clicks pass through to the board scene.
##
## New game starts a fresh local game (mirroring the Space key);
## it is disabled during networked games, where starting over
## would drop the peer — online rematches are the game-over
## scene's job. The Main menu button mirrors Esc: a local game
## returns to the menu, while a networked game quits instead of
## stranding the peer mid-game, so its label switches to "Quit
## game" then. The Game select button instead ends the session
## in place — dropping a live networked connection is the same
## peer-facing outcome as quitting (the peer sees a disconnect
## either way) — and then switches straight to
## res://game_select.tscn. Android's back button reaches the same
## handler via main.gd.
##
## Refreshes from the core's query funcs on its
## board_changed / state_changed / message_changed /
## net_status_changed signals.

export var hint_text: String = "Click a piece, then a highlighted square."

## Touch UI (Android/iOS or any touchscreen host): fonts scale by
## TOUCH_FONT_SCALE and sidebar buttons grow to TOUCH_BUTTON_HEIGHT
## so they stay finger-sized, mirroring klondike's touch UI.
const TOUCH_FONT_SCALE = 2.0
const BUTTON_HEIGHT = 48.0
const TOUCH_BUTTON_HEIGHT = 120.0
const SEPARATION = 12
const TOUCH_SEPARATION = 24

## Design-time font sizes from hud.tscn; apply_layout() multiplies
## them by the touch scale on touch hosts.
const TURN_FONT_SIZE = 24
const MESSAGE_FONT_SIZE = 26
const HINT_FONT_SIZE = 20
const BUTTON_FONT_SIZE = 20

var core: Node = null

onready var sidebar: VBoxContainer = $Sidebar
onready var turn_label: Label = $Sidebar/TurnLabel
onready var message_label: Label = $Sidebar/MessageLabel
onready var hint_label: Label = $Sidebar/HintLabel
onready var new_game_button: Button = $Sidebar/NewGameButton
onready var menu_button: Button = $Sidebar/MenuButton
onready var game_select_button: Button = $Sidebar/GameSelectButton


func _ready() -> void:
	new_game_button.connect("pressed", self, "request_new_game")
	menu_button.connect("pressed", self, "request_exit_to_menu")
	game_select_button.connect("pressed", self, "request_exit_to_game_select")


func bind_core(new_core: Node) -> void:
	core = new_core
	# Deferred: these fire from inside a Rust core call, and refresh()
	# re-enters the core (gdnative 0.11 rejects re-entrant borrows),
	# which would blank the labels. Run next idle.
	core.connect("board_changed", self, "_on_refresh_deferred")
	core.connect("state_changed", self, "_on_refresh_deferred")
	core.connect("message_changed", self, "_on_refresh_deferred")
	core.connect("net_status_changed", self, "_on_refresh_deferred")
	refresh()


func _on_refresh_deferred(_unused = null) -> void:
	call_deferred("refresh")


## Position the sidebar into the region main.gd computes for the
## current viewport size and safe-area insets. The VBoxContainer
## stacks the labels and buttons from its top; this only scales
## the fonts, button heights and separation on touch hosts so the
## buttons stay tappable.

## Godot 3 has no font-size theme override; build a DynamicFont at the
## requested size from the theme's default family.
func _font_at_size(size: int) -> DynamicFont:
	var f := DynamicFont.new()
	f.font_data = preload("res://assets/fonts/Lato-Regular.ttf")
	f.size = size
	return f


func apply_layout(sidebar_rect: Rect2, touch: bool) -> void:
	var font_scale := TOUCH_FONT_SCALE if touch else 1.0
	turn_label.add_font_override("font", _font_at_size(int(TURN_FONT_SIZE * font_scale)))
	message_label.add_font_override("font", _font_at_size(int(MESSAGE_FONT_SIZE * font_scale)))
	hint_label.add_font_override("font", _font_at_size(int(HINT_FONT_SIZE * font_scale)))
	new_game_button.add_font_override("font", _font_at_size(int(BUTTON_FONT_SIZE * font_scale)))
	menu_button.add_font_override("font", _font_at_size(int(BUTTON_FONT_SIZE * font_scale)))
	game_select_button.add_font_override("font", _font_at_size(int(BUTTON_FONT_SIZE * font_scale)))

	var button_height := TOUCH_BUTTON_HEIGHT if touch else BUTTON_HEIGHT
	new_game_button.rect_min_size.y = button_height
	menu_button.rect_min_size.y = button_height
	game_select_button.rect_min_size.y = button_height
	sidebar.add_constant_override("separation", TOUCH_SEPARATION if touch else SEPARATION)

	sidebar.rect_position = sidebar_rect.position
	sidebar.rect_size = sidebar_rect.size


## Start a fresh local game, mirroring the Space key on the board
## scene. Networked games refuse (the button is disabled then):
## starting over would silently drop the peer, and online rematches
## belong to the game-over scene's rematch flow.
func request_new_game() -> void:
	if core == null or _core_bool(core.is_network_game()):
		return
	core.start_local_game()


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
	if _core_bool(core.is_network_game()):
		core.quit_game()
		return true
	var ok: bool = _core_bool(core.return_to_menu())
	if not ok or str(core.get_app_state()) != "menu":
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
	var ok: bool = _core_bool(core.return_to_menu())
	if not ok or str(core.get_app_state()) != "menu":
		_show_error("Error: failed to leave the game")
		return false
	get_tree().change_scene_to(load("res://game_select.tscn"))
	return true


func _show_error(msg: String) -> void:
	push_error(msg)
	message_label.text = msg
	message_label.visible = true





func refresh() -> void:
	if core == null:
		return
	_refresh_turn_label()
	_refresh_message_label()
	_refresh_hint_label()
	_refresh_menu_button()
	_refresh_new_game_button()


func _refresh_new_game_button() -> void:
	# Starting over mid-network-game would drop the peer without
	# even a quit's finality, so the button disables there (the
	# same cases the board scene's Space key ignores).
	var networked := _core_bool(core.is_network_game())
	new_game_button.disabled = networked
	new_game_button.hint_tooltip = "Unavailable in online games" if networked else "Start a fresh local game (Space)"


func _refresh_menu_button() -> void:
	# Label/tooltip say what the button will actually do:
	# returning to the menu mid-network-game would strand the
	# peer, so networked games quit (as Esc/Q always have).
	if _core_bool(core.is_network_game()):
		menu_button.text = "Quit game"
		menu_button.hint_tooltip = "Leave this online game and quit (Esc)"
	else:
		menu_button.text = "Main menu"
		menu_button.hint_tooltip = "Return to the main menu (Esc)"


func _refresh_turn_label() -> void:
	var current_val = core.get_current_color()
	var current := str(current_val) if current_val != null else ""
	var suffix := ""
	if (current == "light" and str(core.get_light_type()) == "ai") or (current == "dark" and str(core.get_dark_type()) == "ai"):
		suffix = " (AI)"
	var middle := " — jump again!" if _core_bool(core.must_jump_again()) else ""
	var light_count = _core_int(core.get_piece_count("light"))
	var dark_count = _core_int(core.get_piece_count("dark"))
	var moves = _core_int(core.get_moves_made())
	# Stacked lines: the sidebar is far narrower than the old
	# full-width top bar, so the single-line phrasing wrapped
	# mid-count and read badly.
	turn_label.text = "Turn: %s%s%s\nLight: %d  Dark: %d\nMoves: %d" % [current.capitalize(), suffix, middle, light_count, dark_count, moves]


func _refresh_message_label() -> void:
	var text := str(core.get_message())
	message_label.text = text
	message_label.visible = not text.empty()


func _refresh_hint_label() -> void:
	var net_status := str(core.get_net_status())
	hint_label.text = net_status if not net_status.empty() else hint_text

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
