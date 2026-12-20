extends Control
## Klondike front-end coordinator (res://klondike/main.tscn).
##
## The board scene (klondike/board.tscn) is self-contained: it owns
## its KlondikeCore node (all rules live in klondike_core via
## rust/klondike/klondike_godot) and deals on ready. This script
## wires that core to the HUD and game-over overlay, starts a fresh
## deal, and routes Esc/back to the board_games game-select page.
##
## Presentation lives in klondike/board.tscn (piles, cards, clicks)
## and this scene's top bar / game-over panel.

@onready var board: Control = $Board
@onready var new_game_button: Button = $VBox/TopBar/NewGameButton
@onready var undo_button: Button = $VBox/TopBar/UndoButton
@onready var auto_button: Button = $VBox/TopBar/AutoButton
@onready var autoplay_button: Button = $VBox/TopBar/AutoplayButton
@onready var autoplay_timer: Timer = $AutoplayTimer
@onready var sound_player: Node = $Board/SoundPlayer
@onready var moves_label: Label = $VBox/TopBar/MovesLabel
@onready var stock_label: Label = $VBox/TopBar/StockLabel
@onready var game_over_panel: ColorRect = $GameOver
@onready var result_label: Label = $GameOver/Center/VBox/ResultLabel
@onready var again_button: Button = $GameOver/Center/VBox/Buttons/AgainButton
@onready var menu_button: Button = $GameOver/Center/VBox/Buttons/MenuButton

var core: Node = null
var _autoplaying := false
## True only while autoplay_step() runs, so its board_changed
## emission doesn't count as manual input and stop the run.
var _in_autoplay_step := false


func _ready() -> void:
	core = board.get_node_or_null("KlondikeCore")
	if core == null or not ClassDB.class_exists("KlondikeCore"):
		push_error("KlondikeCore extension node missing - build rust/klondike/klondike_godot first (see godot/board_games/README.md).")
		return
	new_game_button.pressed.connect(_on_new_game)
	undo_button.pressed.connect(_on_undo)
	auto_button.pressed.connect(_on_auto)
	autoplay_button.pressed.connect(_on_autoplay_toggle)
	autoplay_timer.timeout.connect(_on_autoplay_timeout)
	again_button.pressed.connect(_on_new_game)
	menu_button.pressed.connect(_on_menu)
	core.board_changed.connect(_on_board_changed)
	core.game_over.connect(_on_game_over)
	_on_new_game()


func _on_new_game() -> void:
	_set_autoplay(false)
	game_over_panel.visible = false
	core.new_game(0)


func _on_undo() -> void:
	_set_autoplay(false)
	core.undo()


func _on_auto() -> void:
	_set_autoplay(false)
	if core.auto_to_foundations() > 0:
		sound_player.play_place()


func _on_autoplay_toggle() -> void:
	_set_autoplay(not _autoplaying)


func _set_autoplay(on: bool) -> void:
	_autoplaying = on
	autoplay_timer.stop()
	if on:
		autoplay_button.text = "Stop"
		autoplay_timer.start()
	else:
		autoplay_button.text = "Autoplay"


func _on_autoplay_timeout() -> void:
	if core.is_won() or core.is_lost():
		_set_autoplay(false)
		return
	_in_autoplay_step = true
	var moved: bool = core.autoplay_step()
	_in_autoplay_step = false
	if moved:
		sound_player.play_place()
	else:
		_set_autoplay(false)


func _on_menu() -> void:
	get_tree().change_scene_to_file("res://game_select.tscn")


func _on_board_changed() -> void:
	# Any board change that didn't come from autoplay_step() is
	# manual input — stop the run so it doesn't fight the player.
	if _autoplaying and not _in_autoplay_step:
		_set_autoplay(false)
	undo_button.disabled = not core.can_undo()
	moves_label.text = "Moves: %d" % core.get_moves_made()
	stock_label.text = "Stock: %d" % core.stock_count()


func _on_game_over(won: bool) -> void:
	_set_autoplay(false)
	result_label.text = "You win!" if won else "No more moves."
	game_over_panel.visible = true


func _input(event: InputEvent) -> void:
	if core == null:
		return
	if event.is_action_pressed("ui_cancel"):
		if game_over_panel.visible:
			game_over_panel.visible = false
		else:
			get_tree().change_scene_to_file("res://game_select.tscn")
		get_viewport().set_input_as_handled()
