extends Control
## Klondike front-end coordinator (res://klondike/main.tscn).
##
## Wires the KlondikeCore extension node (all rules live in
## klondike_core via rust/klondike/klondike_godot) to the board and
## HUD scenes, starts a fresh deal, shows the win/lose overlay, and
## routes Esc/back to the board_games game-select page.
##
## Presentation lives in klondike/board.tscn (piles, cards, clicks)
## and this scene's top bar / game-over panel.

@onready var board: Control = $VBox/Board
@onready var new_game_button: Button = $VBox/TopBar/NewGameButton
@onready var undo_button: Button = $VBox/TopBar/UndoButton
@onready var auto_button: Button = $VBox/TopBar/AutoButton
@onready var moves_label: Label = $VBox/TopBar/MovesLabel
@onready var stock_label: Label = $VBox/TopBar/StockLabel
@onready var game_over_panel: ColorRect = $GameOver
@onready var result_label: Label = $GameOver/Center/VBox/ResultLabel
@onready var again_button: Button = $GameOver/Center/VBox/Buttons/AgainButton
@onready var menu_button: Button = $GameOver/Center/VBox/Buttons/MenuButton

var core: Node = null


func _ready() -> void:
	core = $KlondikeCore as Node
	if core == null or not ClassDB.class_exists("KlondikeCore"):
		push_error("KlondikeCore extension node missing - build rust/klondike/klondike_godot first (see godot/board_games/README.md).")
		return
	board.bind_core(core)
	new_game_button.pressed.connect(_on_new_game)
	undo_button.pressed.connect(_on_undo)
	auto_button.pressed.connect(_on_auto)
	again_button.pressed.connect(_on_new_game)
	menu_button.pressed.connect(_on_menu)
	core.board_changed.connect(_on_board_changed)
	core.game_over.connect(_on_game_over)
	_on_new_game()


func _on_new_game() -> void:
	game_over_panel.visible = false
	core.new_game(0)


func _on_undo() -> void:
	core.undo()


func _on_auto() -> void:
	core.auto_to_foundations()


func _on_menu() -> void:
	get_tree().change_scene_to_file("res://game_select.tscn")


func _on_board_changed() -> void:
	undo_button.disabled = not core.can_undo()
	moves_label.text = "Moves: %d" % core.get_moves_made()
	stock_label.text = "Stock: %d" % core.stock_count()


func _on_game_over(won: bool) -> void:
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
