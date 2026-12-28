extends Control

const CARD_ASPECT = 1.4

var core: Node = null

onready var board_area: Control = $VBox/BoardArea
onready var tableau: Control = $VBox/BoardArea/Tableau
onready var stock: Node = $VBox/BoardArea/Stock
onready var new_game_button: Button = $VBox/TopBar/NewGameButton
onready var undo_button: Button = $VBox/TopBar/UndoButton
onready var seed_button: Button = $VBox/TopBar/SeedButton
onready var top_menu_button: Button = $VBox/TopBar/TopMenuButton
onready var seed_panel: Control = $SeedPanel
onready var seed_input: LineEdit = $SeedPanel/Center/VBox/SeedInput
onready var moves_label: Label = $VBox/TopBar/MovesLabel
onready var stock_label: Label = $VBox/TopBar/StockLabel
onready var seed_label: Label = $SeedLabel
onready var game_over_panel: ColorRect = $GameOver
onready var sound_player: Node = $SoundPlayer
onready var result_label: Label = $GameOver/Center/VBox/ResultLabel
onready var again_button: Button = $GameOver/Center/VBox/Buttons/AgainButton
onready var menu_button: Button = $GameOver/Center/VBox/Buttons/MenuButton

var card_w := 72.0
var card_h := card_w * CARD_ASPECT

func _ready() -> void:
	connect("resized", self, "refresh")
	if board_area != null:
		board_area.connect("resized", self, "refresh")
	if core == null:
		var own_core: Node = get_node_or_null("SpiderCore")
		if own_core == null:
			push_error("SpiderCore node missing - board.tscn should include it (see godot/board_games_godot3/rust).")
		else:
			bind_core(own_core)
			own_core.new_game(0)
	connect_ui()
	refresh()


func connect_ui() -> void:
	new_game_button.connect("pressed", self, "_on_new_game")
	undo_button.connect("pressed", self, "_on_undo")
	seed_button.connect("pressed", self, "_on_seed_button")
	top_menu_button.connect("pressed", self, "_on_menu")
	again_button.connect("pressed", self, "_on_new_game")
	menu_button.connect("pressed", self, "_on_menu")
	if seed_input != null:
		var deal_button: Button = $SeedPanel/Center/VBox/Buttons/DealButton
		var cancel_button: Button = $SeedPanel/Center/VBox/Buttons/CancelButton
		deal_button.connect("pressed", self, "_on_deal_seed")
		cancel_button.connect("pressed", self, "_on_cancel_seed")
	if stock != null:
		stock.connect("input_event", self, "_on_stock_input")
	if tableau != null:
		tableau.connect("card_input", self, "_on_tableau_card_input")
		tableau.connect("slot_input", self, "_on_tableau_slot_input")


func bind_core(new_core: Node) -> void:
	if core == new_core:
		return
	core = new_core
	# Deferred: board_changed fires from inside a Rust core call, and
	# refresh() re-enters the core (gdnative 0.11 rejects re-entrant
	# borrows), which would drop cards as their queries returned null.
	core.connect("board_changed", self, "_on_board_changed_deferred")
	core.connect("game_over", self, "_on_game_over")
	refresh()


func _on_board_changed_deferred() -> void:
	call_deferred("refresh")


func refresh() -> void:
	if core == null:
		return
	if undo_button != null:
		undo_button.disabled = not _core_bool(core.can_undo())
	if moves_label != null:
		moves_label.text = "Moves: %d" % _core_int(core.get_moves_made())
	if stock_label != null:
		stock_label.text = "Stock: %d" % _core_int(core.stock_count())
	if seed_label != null:
		var s: int = _core_int(core.get_seed())
		seed_label.visible = s >= 0
		if s >= 0:
			seed_label.text = "Seed: %d" % s
	var piles: Array = []
	for pile in 10:
		var pile_len: int = _core_int(core.tableau_len(pile))
		var infos: Array = []
		for i in pile_len:
			var info = core.tableau_card(pile, i)
			if info != null and not info.empty():
				infos.append(info)
		piles.append(infos)
	if tableau != null:
		tableau.set_card_size(Vector2(card_w, card_h))
		tableau.set_state(piles)
		_apply_selection_highlight()
	if stock != null:
		stock.rect_position = Vector2(16.0, 10.0)
		stock.rect_size = Vector2(card_w, card_h)
		stock.set_state(_core_bool(core.can_draw_stock()), _core_int(core.stock_count()))


func _apply_selection_highlight() -> void:
	var sel = core.get_selection()
	if sel == null or sel.get("kind", "") != "tableau":
		return
	var pile: int = sel.get("pile", -1)
	var start: int = sel.get("start", -1)
	var cards: Array = tableau.pile_cards(pile)
	for i in range(max(start, 0), cards.size()):
		cards[i].set_highlighted(true)


func _is_click(event: InputEvent) -> bool:
	if not (event is InputEventMouseButton):
		return false
	var mb := event as InputEventMouseButton
	return mb.pressed and mb.button_index == BUTTON_LEFT and not mb.doubleclick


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
	_start_game(0)


func _on_undo() -> void:
	if core == null:
		return
	core.undo()


func _on_seed_button() -> void:
	if seed_panel != null:
		seed_panel.visible = true
		seed_input.grab_focus()
		seed_input.select_all()


func _on_deal_seed() -> void:
	# Empty or non-numeric input parses to 0, which deals randomly.
	_start_game(seed_input.text.to_int())


func _on_cancel_seed() -> void:
	if seed_panel != null:
		seed_panel.visible = false


func _on_menu() -> void:
	get_tree().change_scene_to(load("res://game_select.tscn"))


func _on_game_over(won: bool) -> void:
	if result_label != null:
		result_label.text = "You win!" if won else "No more moves."
	if game_over_panel != null:
		game_over_panel.visible = true


func _start_game(deal_seed: int) -> void:
	if core == null:
		return
	if game_over_panel != null:
		game_over_panel.visible = false
	if seed_panel != null:
		seed_panel.visible = false
	core.new_game(deal_seed)


func _input(event: InputEvent) -> void:
	if Engine.editor_hint or core == null:
		return
	if event.is_action_pressed("ui_cancel"):
		# Mark handled before any branch: change_scene_to_file
		# removes this node from the tree, after which
		# get_viewport() returns null.
		get_viewport().set_input_as_handled()
		if seed_panel != null and seed_panel.visible:
			seed_panel.visible = false
		elif game_over_panel != null and game_over_panel.visible:
			game_over_panel.visible = false
		else:
			get_tree().change_scene_to(load("res://game_select.tscn"))


## bool()/int() fail on null in Godot 3; a bound core's GDNative script
## may not be attached when refresh runs during the parent's _ready (or
## inside a signal handler while Rust holds its borrow), so treat a null
## query as false/0 instead of erroring.
func _core_bool(value) -> bool:
	return value != null and bool(value)


func _core_int(value) -> int:
	return 0 if value == null else int(value)
