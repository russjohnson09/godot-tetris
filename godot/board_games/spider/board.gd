extends Control

const CARD_ASPECT := 1.4
const CARD_SCENE := preload("res://spider/card.tscn")

var core: Node = null

@onready var board_area: Control = $VBox/BoardArea
@onready var tableau: Control = $VBox/BoardArea/Tableau
@onready var stock: Node = $VBox/BoardArea/Stock
@onready var new_game_button: Button = $VBox/TopBar/NewGameButton
@onready var undo_button: Button = $VBox/TopBar/UndoButton
@onready var moves_label: Label = $VBox/TopBar/MovesLabel
@onready var stock_label: Label = $VBox/TopBar/StockLabel
@onready var seed_label: Label = $VBox/TopBar/SeedLabel
@onready var game_over_panel: ColorRect = $GameOver
@onready var sound_player: Node = $SoundPlayer
@onready var result_label: Label = $GameOver/Center/VBox/ResultLabel
@onready var again_button: Button = $GameOver/Center/VBox/Buttons/AgainButton
@onready var menu_button: Button = $GameOver/Center/VBox/Buttons/MenuButton

var card_w := 72.0
var card_h := card_w * CARD_ASPECT

func _ready() -> void:
	resized.connect(refresh)
	if board_area != null:
		board_area.resized.connect(refresh)
	if core == null:
		var own_core: Node = get_node_or_null("SpiderCore")
		if own_core == null:
			push_error("SpiderCore node missing - board.tscn should include it (see rust/spider/spider_godot).")
		else:
			bind_core(own_core)
			own_core.new_game(0)
	connect_ui()
	refresh()


func connect_ui() -> void:
	new_game_button.pressed.connect(_on_new_game)
	undo_button.pressed.connect(_on_undo)
	again_button.pressed.connect(_on_new_game)
	menu_button.pressed.connect(_on_menu)
	if stock != null:
		stock.input_event.connect(_on_stock_input)
	if tableau != null:
		tableau.card_input.connect(_on_tableau_card_input)
		tableau.slot_input.connect(_on_tableau_slot_input)


func bind_core(new_core: Node) -> void:
	if core == new_core:
		return
	core = new_core
	core.board_changed.connect(refresh)
	core.game_over.connect(_on_game_over)
	refresh()


func refresh() -> void:
	if core == null:
		return
	if undo_button != null:
		undo_button.disabled = not core.can_undo()
	if moves_label != null:
		moves_label.text = "Moves: %d" % core.get_moves_made()
	if stock_label != null:
		stock_label.text = "Stock: %d" % core.stock_count()
	var piles: Array = []
	for pile in 10:
		var len = core.tableau_len(pile)
		var infos: Array = []
		for i in len:
			var info: Dictionary = core.tableau_card(pile, i)
			if not info.is_empty():
				infos.append(info)
		piles.append(infos)
	if tableau != null:
		tableau.set_card_size(Vector2(card_w, card_h))
		tableau.set_state(piles)
		_apply_selection_highlight()
	if stock != null:
		# One card-sized rect at the top-left, above the tableau
		# columns (whose tops start below the card row + gap).
		stock.position = Vector2(16.0, 10.0)
		stock.size = Vector2(card_w, card_h)
		stock.set_state(core.can_draw_stock(), core.stock_count())
	if seed_label != null:
		var s: int = core.get_seed()
		seed_label.visible = s >= 0
		if s >= 0:
			seed_label.text = "Seed: %d" % s


## Tint the picked-up run so the player can see what is held.
## Runs after set_state(), which rebuilds the card nodes.
func _apply_selection_highlight() -> void:
	var sel: Dictionary = core.get_selection()
	if sel.get("kind", "") != "tableau":
		return
	var pile: int = sel.get("pile", -1)
	var start: int = sel.get("start", -1)
	var cards: Array = tableau.pile_cards(pile)
	for i in range(maxi(start, 0), cards.size()):
		cards[i].set_highlighted(true)


## Only a primary-button press counts as a click; gui_input also
## delivers motion, releases, and double-click presses.
func _is_click(event: InputEvent) -> bool:
	if not (event is InputEventMouseButton):
		return false
	var mb := event as InputEventMouseButton
	return mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT and not mb.double_click


func _on_tableau_card_input(event: InputEvent, pile: int, index: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.has_selection() and core.drop_on_tableau(pile):
		sound_player.play_place()
		return
	core.pick_tableau(pile, index)


func _on_tableau_slot_input(event: InputEvent, pile: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.has_selection() and core.drop_on_tableau(pile):
		sound_player.play_place()


func _on_stock_input(event: InputEvent) -> void:
	if core == null or not _is_click(event):
		return
	if core.click_stock():
		sound_player.play_place()


func _on_new_game() -> void:
	if core == null:
		return
	if game_over_panel != null:
		game_over_panel.visible = false
	core.new_game(0)


func _on_undo() -> void:
	if core == null:
		return
	core.undo()


func _on_menu() -> void:
	get_tree().change_scene_to_file("res://game_select.tscn")


func _on_game_over(won: bool) -> void:
	if result_label != null:
		result_label.text = "You win!" if won else "No more moves."
	if game_over_panel != null:
		game_over_panel.visible = true


func _on_seed_changed() -> void:
	if seed_label != null:
		var s: int = core.get_seed()
		seed_label.visible = s >= 0
		if s >= 0:
			seed_label.text = "Seed: %d" % s


func _input(event: InputEvent) -> void:
	if Engine.is_editor_hint() or core == null:
		return
	if event.is_action_pressed("ui_cancel"):
		if game_over_panel != null and game_over_panel.visible:
			game_over_panel.visible = false
		else:
			get_tree().change_scene_to_file("res://game_select.tscn")
		get_viewport().set_input_as_handled()
