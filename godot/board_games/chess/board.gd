extends Control
## Coordinator for the scene-based chess front-end
## (res://chess/board.tscn, launched from game_select.tscn).
##
## Presentation lives in this scene's children: BoardView draws the
## board/pieces/highlights and owns board clicks, the Rust
## ChessCore node (rust/chess/chess_godot) is a headless logic node
## that owns rules, selection legality, the AI and the game state,
## and the GameOver / PromotionPopup panels are plain
## Control children (the SoundPlayer lives inside
## chess/board_view.tscn and binds itself in bind_core). This
## script only
## wires them together: it shows/hides panels with the core's app
## state, relays menu choices to start_game(), routes promotion
## popup clicks to choose_promotion(), and handles back
## navigation (Esc/Q: close the promotion popup, leave to the
## menu from playing/game-over, back to game-select from the
## menu). The start menu itself is the instanced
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
@onready var promotion_popup: CanvasLayer = $PromotionPopup
@onready var queen_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/QueenButton
@onready var rook_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/RookButton
@onready var bishop_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/BishopButton
@onready var knight_button: Button = $PromotionPopup/Center/Panel/VBox/PieceRow/KnightButton
@onready var cancel_promotion_button: Button = $PromotionPopup/Center/Panel/VBox/CancelButton

## Minimum gap between two handled back presses, in msec (guards
## platforms that deliver one press as both a key event and a
## window notification).
const BACK_DEBOUNCE_MSEC := 500

var last_back_msec: int = -1000000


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
	queen_button.pressed.connect(_on_promotion_chosen.bind("queen"))
	rook_button.pressed.connect(_on_promotion_chosen.bind("rook"))
	bishop_button.pressed.connect(_on_promotion_chosen.bind("bishop"))
	knight_button.pressed.connect(_on_promotion_chosen.bind("knight"))
	cancel_promotion_button.pressed.connect(_on_promotion_cancelled)
	core.state_changed.connect(_on_state_changed)
	core.promotion_pending.connect(_on_promotion_pending)
	core.message_changed.connect(_on_message_changed)
	core.board_changed.connect(_refresh_status)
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
	# GameMode/HumanSide are string-backed enums on ChessCore —
	# pass the variant names ("Ai"/"Human", "White"/"Black").
	var side := "White" if side_option.selected == 0 else "Black"
	core.start_game("Ai", side, difficulty_option.selected + 1)


func _on_human_pressed() -> void:
	core.start_game("Human", "White", difficulty_option.selected + 1)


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


func _on_promotion_chosen(kind: String) -> void:
	core.choose_promotion(kind)
	promotion_popup.visible = false


func _on_promotion_cancelled() -> void:
	core.cancel_promotion()
	promotion_popup.visible = false


func _on_promotion_pending() -> void:
	promotion_popup.visible = true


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
		promotion_popup.visible = false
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
	if key_event.keycode != KEY_ESCAPE and key_event.keycode != KEY_Q:
		return
	var state := String(core.get_app_state())
	# "playing" is left to board_view's own Esc/U handling; every
	# branch we act on claims the event so no other
	# _unhandled_input listener takes a second step back.
	if promotion_popup.visible:
		_on_promotion_cancelled()
		get_viewport().set_input_as_handled()
	elif state == "game_over":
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
