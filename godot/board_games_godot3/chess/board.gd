extends Control
## Coordinator for the scene-based chess front-end
## (res://chess/board.tscn, launched from game_select.tscn).
##
## Presentation lives in this scene's children: BoardView draws the
## board/pieces/highlights, owns board clicks and the promotion
## popup (chess/promotion_popup.tscn inside board_view.tscn), the
## Rust ChessCore node (godot/board_games_godot3/rust — the `chess` module) is a headless logic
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

onready var core: Node = $BoardView/ChessCore
onready var board_view: Node2D = $BoardView
onready var top_bar: HBoxContainer = $TopBar
onready var status_label: Label = $TopBar/StatusLabel
onready var undo_button: Button = $TopBar/UndoButton
onready var restart_button: Button = $TopBar/RestartButton
onready var menu_button: Button = $TopBar/MenuButton
onready var message_label: Label = $MessageLabel
onready var start_menu: Control = $StartMenu
onready var side_option: OptionButton = $StartMenu/Center/VBox/SideOption
onready var difficulty_option: OptionButton = $StartMenu/Center/VBox/DifficultyOption
onready var ai_button: Button = $StartMenu/Center/VBox/AiButton
onready var human_button: Button = $StartMenu/Center/VBox/HumanButton
onready var back_button: Button = $StartMenu/Center/VBox/BackButton
onready var game_over: Control = $GameOver
onready var result_label: Label = $GameOver/Center/Panel/VBox/ResultLabel
onready var new_game_button: Button = $GameOver/Center/Panel/VBox/NewGameButton
onready var game_over_menu_button: Button = $GameOver/Center/Panel/VBox/MenuButton

## Minimum gap between two handled back presses, in msec (guards
## platforms that deliver one press as both a key event and a
## window notification).
const BACK_DEBOUNCE_MSEC = 500

var last_back_msec: int = -1000000


func _ready() -> void:
	if core == null or core.get_script() == null:
		push_error("ChessCore extension node missing - build godot/board_games_godot3/rust first (./build.sh).")
		return
	_populate_menu_options()
	board_view.bind_core(core)
	ai_button.connect("pressed", self, "_on_ai_pressed")
	human_button.connect("pressed", self, "_on_human_pressed")
	back_button.connect("pressed", self, "_on_back_pressed")
	undo_button.connect("pressed", self, "_on_undo_pressed")
	restart_button.connect("pressed", self, "_on_restart_pressed")
	menu_button.connect("pressed", self, "_on_menu_pressed")
	new_game_button.connect("pressed", self, "_on_new_game_pressed")
	game_over_menu_button.connect("pressed", self, "_on_game_over_menu_pressed")
	core.connect("state_changed", self, "_on_state_changed")
	core.connect("message_changed", self, "_on_message_changed")
	core.connect("board_changed", self, "_refresh_status_deferred")
	_on_state_changed(str(core.get_app_state()))
	_on_message_changed(str(core.get_message()))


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
	var side: int = core.human_side_white() if side_option.selected == 0 else core.human_side_black()
	core.start_game(core.game_mode_ai(), side, difficulty_option.selected + 1)


func _on_human_pressed() -> void:
	core.start_game(core.game_mode_human(), core.human_side_white(), difficulty_option.selected + 1)


func _on_back_pressed() -> void:
	get_tree().change_scene_to(load("res://game_select.tscn"))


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
	message_label.visible = not text.empty()


func _refresh_status() -> void:
	status_label.text = str(core.get_status_text())
	status_label.visible = str(core.get_app_state()) == "playing"


## board_changed fires from inside a Rust core call; defer the status
## read so it doesn't re-enter the core while Rust holds its borrow.
func _refresh_status_deferred() -> void:
	call_deferred("_refresh_status")


func _on_state_changed(state: String) -> void:
	start_menu.visible = state == "menu"
	board_view.visible = state != "menu"
	top_bar.visible = state == "playing"
	message_label.visible = state == "playing" and not message_label.text.empty()
	game_over.visible = state == "game_over"
	# Deferred: state_changed fires from inside a Rust core call, and
	# the refresh/status reads below re-enter the core (gdnative 0.11
	# rejects re-entrant &mut borrows).
	call_deferred("_apply_state", state)


func _apply_state(state: String) -> void:
	if state == "game_over":
		result_label.text = str(core.get_result_text())
	elif state == "playing":
		board_view.refresh()
	_refresh_status()


func _unhandled_input(event: InputEvent) -> void:
	if core == null:
		return
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	if key_event.scancode != KEY_ESCAPE and key_event.scancode != KEY_Q:
		return
	var state := str(core.get_app_state())
	# "playing" (including the promotion popup's Esc-to-cancel)
	# is left to board_view's own key handling; every branch we
	# act on claims the event so no other
	# _unhandled_input listener takes a second step back.
	if state == "game_over":
		core.return_to_menu()
		get_viewport().set_input_as_handled()
	elif state == "menu" and _back_press_ready():
		last_back_msec = OS.get_ticks_msec()
		# Mark handled before the scene change: change_scene_to_file
		# removes this node from the tree, after which
		# get_viewport() returns null.
		get_viewport().set_input_as_handled()
		get_tree().change_scene_to(load("res://game_select.tscn"))


func _back_press_ready() -> bool:
	return OS.get_ticks_msec() - last_back_msec >= BACK_DEBOUNCE_MSEC
