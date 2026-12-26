extends Control
## Coordinator for the scene-based chess front-end
## (res://chess/board.tscn, launched from game_select.tscn).
##
## Presentation lives in this scene's children: BoardView draws the
## board/pieces/highlights, owns board clicks and the promotion
## popup (chess/promotion_popup.tscn inside board_view.tscn), the
## Rust ChessCore node (rust/chess/chess_godot) is a headless logic
## node that owns rules, selection legality, the AI and the game
## state, and the GameOver panel is a plain
## Control child (the SoundPlayer lives inside
## chess/board_view.tscn and binds itself in bind_core). This
## script only
## wires them together: it shows/hides panels with the core's app
## state, relays menu choices to start_game(), and handles back
## navigation (Esc/Q: leave to the menu from playing/game-over,
## back to game-select from the menu). The start menu itself is
## the instanced
## chess/start_menu.tscn scene; it is saved hidden so the board
## stays visible in the editor — _on_state_changed owns its
## runtime visibility.

@onready var core: Node = $BoardView/ChessCore
@onready var board_view: Node2D = $BoardView
@onready var top_bar: HBoxContainer = $TopBar
@onready var status_label: Label = $TopBar/StatusLabel
@onready var undo_button: Button = $TopBar/UndoButton
@onready var restart_button: Button = $TopBar/RestartButton
@onready var menu_button: Button = $TopBar/MenuButton
@onready var message_label: Label = $MessageLabel
@onready var start_menu: Control = $StartMenu
@onready var side_option: OptionButton = $StartMenu/Center/VBox/SideOption
@onready var difficulty_option: OptionButton = $StartMenu/Center/VBox/DifficultyOption
@onready var ai_button: Button = $StartMenu/Center/VBox/AiButton
@onready var human_button: Button = $StartMenu/Center/VBox/HumanButton
@onready var back_button: Button = $StartMenu/Center/VBox/BackButton
@onready var game_over: Control = $GameOver
@onready var result_label: Label = $GameOver/Center/Panel/VBox/ResultLabel
@onready var new_game_button: Button = $GameOver/Center/Panel/VBox/NewGameButton
@onready var game_over_menu_button: Button = $GameOver/Center/Panel/VBox/MenuButton

## Minimum gap between two handled back presses, in msec (guards
## platforms that deliver one press as both a key event and a
## window notification).
const BACK_DEBOUNCE_MSEC := 500

const SafeArea := preload("res://scenes/safe_area.gd")
## Playing-screen layout metrics (canvas units): the top bar across
## the top, the square board sized to the remaining space below it
## (so squares stay finger-sized on phones), and the message label
## above the bottom edge. Everything is inset by the mobile safe
## area (notch / gesture bar / rounded corners) on Android/iOS.
const MARGIN := 16.0
const TOP_BAR_HEIGHT := 56.0
const MESSAGE_HEIGHT := 48.0
## Smallest board edge length in px; below that the squares would be
## unusable, so the layout never shrinks the board past it.
const MIN_BOARD_PX := 256.0

var last_back_msec: int = -1000000
## Set once _apply_touch_ui() has grown the menu controls so a
## second call doesn't compound the font scale.
var _touch_ui_scaled := false


func _ready() -> void:
	if core == null or not ClassDB.class_exists("ChessCore"):
		push_error("ChessCore extension node missing - build rust/chess/chess_godot first (see README.md).")
		return
	_populate_menu_options()
	board_view.bind_core(core)
	ai_button.pressed.connect(_on_ai_pressed)
	human_button.pressed.connect(_on_human_pressed)
	back_button.pressed.connect(_on_back_pressed)
	undo_button.pressed.connect(_on_undo_pressed)
	restart_button.pressed.connect(_on_restart_pressed)
	menu_button.pressed.connect(_on_menu_pressed)
	new_game_button.pressed.connect(_on_new_game_pressed)
	game_over_menu_button.pressed.connect(_on_game_over_menu_pressed)
	core.state_changed.connect(_on_state_changed)
	core.message_changed.connect(_on_message_changed)
	core.board_changed.connect(_refresh_status)
	get_viewport().size_changed.connect(_compute_layout)
	_compute_layout()
	if SafeArea.is_touch_ui():
		_apply_touch_ui()
	_on_state_changed(String(core.get_app_state()))
	_on_message_changed(String(core.get_message()))


func _populate_menu_options() -> void:
	side_option.clear()
	side_option.add_item("White (bottom)")
	side_option.add_item("Black (top)")
	difficulty_option.clear()
	# Levels run Novice..Master (1..5), matching chess_core's
	# Difficulty levels; Casual is the default.
	var names := ["Novice", "Casual", "Skilled", "Expert", "Master"]
	for i in range(names.size()):
		difficulty_option.add_item("%s (level %d)" % [names[i], i + 1])
	difficulty_option.select(1)


func _on_ai_pressed() -> void:
	var side: int = ChessCore.HUMAN_SIDE_WHITE if side_option.selected == 0 else ChessCore.HUMAN_SIDE_BLACK
	core.start_game(ChessCore.GAME_MODE_AI, side, difficulty_option.selected + 1)


func _on_human_pressed() -> void:
	core.start_game(ChessCore.GAME_MODE_HUMAN, ChessCore.HUMAN_SIDE_WHITE, difficulty_option.selected + 1)


func _on_back_pressed() -> void:
	get_tree().change_scene_to_file("res://game_select.tscn")


func _on_undo_pressed() -> void:
	core.undo_move()


func _on_restart_pressed() -> void:
	core.restart_game()


func _on_menu_pressed() -> void:
	core.return_to_menu()


func _on_new_game_pressed() -> void:
	core.restart_game()


func _on_game_over_menu_pressed() -> void:
	core.return_to_menu()


func _on_message_changed(text: String) -> void:
	message_label.text = text
	message_label.visible = not text.is_empty()


func _refresh_status() -> void:
	status_label.text = String(core.get_status_text())
	status_label.visible = String(core.get_app_state()) == "playing"


func _on_state_changed(state: String) -> void:
	start_menu.visible = state == "menu"
	board_view.visible = state != "menu"
	top_bar.visible = state == "playing"
	message_label.visible = state == "playing" and not message_label.text.is_empty()
	game_over.visible = state == "game_over"
	if state == "game_over":
		result_label.text = String(core.get_result_text())
	elif state == "playing":
		board_view.refresh()
	_refresh_status()


## Lay out the playing screen for the current viewport: the top bar
## across the top (below the notch), the square board sized to the
## remaining space so squares stay finger-sized on phones, and the
## message label above the bottom gesture area. Everything is inset
## by the mobile safe area on Android/iOS; on desktop the insets are
## zero. Runs once on ready and again on every viewport resize,
## which covers rotation.
func _compute_layout() -> void:
	if get_viewport() == null:
		return
	var insets := SafeArea.insets(self)
	var full := get_viewport().get_visible_rect()
	var region := Rect2(
		full.position + Vector2(insets.x, insets.y),
		full.size - Vector2(insets.x + insets.z, insets.y + insets.w))
	if top_bar != null:
		top_bar.position = Vector2(region.position.x + MARGIN, region.position.y + MARGIN)
		top_bar.size = Vector2(region.size.x - MARGIN * 2.0, TOP_BAR_HEIGHT)
	if board_view != null:
		var avail_w := region.size.x - MARGIN * 2.0
		var avail_h := region.size.y - TOP_BAR_HEIGHT - MESSAGE_HEIGHT - MARGIN * 2.0
		var board_pixels := maxf(MIN_BOARD_PX, minf(avail_w, avail_h))
		board_view.cell_size = board_pixels / 8.0
		board_view.position = Vector2(
			region.position.x + MARGIN + (avail_w - board_pixels) / 2.0,
			region.position.y + TOP_BAR_HEIGHT + MARGIN + (avail_h - board_pixels) / 2.0)
	if message_label != null:
		# Anchored to the bottom centre; lift it above the gesture
		# area on phones (and above the window edge on desktop).
		message_label.offset_top = -MESSAGE_HEIGHT - 16.0 - insets.w
		message_label.offset_bottom = -16.0 - insets.w


## Grow the menu controls — the top bar, start menu, game-over panel
## and promotion popup — for finger-sized taps: fonts get
## TOUCH_FONT_SCALE bigger and buttons/toggles/fields get a
## TOUCH_TAP_MIN-tall target. Idempotent; _ready() calls it once on
## touch devices.
func _apply_touch_ui() -> void:
	if _touch_ui_scaled:
		return
	_touch_ui_scaled = true
	var ui_roots: Array[Node] = [
		top_bar,
		start_menu,
		game_over,
		get_node_or_null("BoardView/PromotionPopup"),
	]
	for ui_root in ui_roots:
		if ui_root == null:
			continue
		for control in ui_root.find_children("*", "Control", true, false):
			_grow_touch_control(control)


func _grow_touch_control(control: Control) -> void:
	var font_size := control.get_theme_font_size("font_size")
	if font_size > 0:
		control.add_theme_font_size_override(
			"font_size", roundi(font_size * SafeArea.TOUCH_FONT_SCALE)
		)
	if control is BaseButton or control is LineEdit:
		control.custom_minimum_size.y = maxf(
			control.custom_minimum_size.y, SafeArea.TOUCH_TAP_MIN
		)


func _unhandled_input(event: InputEvent) -> void:
	if core == null:
		return
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	if key_event.keycode != KEY_ESCAPE and key_event.keycode != KEY_Q:
		return
	var state := String(core.get_app_state())
	# "playing" (including the promotion popup's Esc-to-cancel)
	# is left to board_view's own key handling; every branch we
	# act on claims the event so no other
	# _unhandled_input listener takes a second step back.
	if state == "game_over":
		core.return_to_menu()
		get_viewport().set_input_as_handled()
	elif state == "menu" and _back_press_ready():
		last_back_msec = Time.get_ticks_msec()
		# Mark handled before the scene change: change_scene_to_file
		# removes this node from the tree, after which
		# get_viewport() returns null.
		get_viewport().set_input_as_handled()
		get_tree().change_scene_to_file("res://game_select.tscn")


func _back_press_ready() -> bool:
	return Time.get_ticks_msec() - last_back_msec >= BACK_DEBOUNCE_MSEC


## Android delivers one back press as both a ui_cancel key event
## (handled by board_view's Esc handling while playing, and by
## _unhandled_input in the menu) and a NOTIFICATION_WM_GO_BACK_REQUEST
## window event; without this handler the second delivery falls
## through to the OS and quits the app. The debounce makes it a
## no-op when the key event already took the step back.
func _notification(what: int) -> void:
	if what != NOTIFICATION_WM_GO_BACK_REQUEST or core == null:
		return
	if _back_press_ready():
		last_back_msec = Time.get_ticks_msec()
		_handle_back()


## One step back for the WM back notification, mirroring the
## Esc behaviour per screen: promotion pending -> cancel it; playing
## -> menu; game over -> menu; menu -> game-select page.
func _handle_back() -> void:
	var state := String(core.get_app_state())
	if state == "playing":
		if bool(core.is_promotion_pending()):
			board_view.cancel_promotion_if_open()
		else:
			core.return_to_menu()
	elif state == "game_over":
		core.return_to_menu()
	else:
		get_tree().change_scene_to_file("res://game_select.tscn")
