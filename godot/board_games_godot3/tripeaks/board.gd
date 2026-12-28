extends Control
## TriPeaks board: renders the three peaks, the ten-card base row,
## the stock and the waste from `TriPeaksCore` board queries, and
## translates clicks into click_peak/click_base/click_stock calls.
##
## All rules live in the Rust `TriPeaksCore` node
## (godot/board_games_godot3/rust — the `tripeaks` module); this script only does layout and
## input. The scene is self-contained: board.tscn carries its own
## TriPeaksCore child, which _ready binds and deals automatically,
## so the board is playable when instanced standalone. A wrapper
## scene may still call bind_core() with a different core before
## ready if it needs shared state (e.g. a fixed seed).
## Card art comes from the shared set at `res://assets/cards/`;
## face-down peak cards use Back01.svg.
##
## Layout follows docs/game_docs/mockups/tripeaks.drawio: each peak
## is one top card, two middle cards, three lower cards, overlapping
## the row above by about half a card height; ten base cards sit in
## front of the peaks; the stock and waste sit centred below.
## Clicking an exposed tableau card whose rank is one away from the
## waste top (Ace/King wrap-around counts) moves it to the waste;
## playable cards are highlighted. Clicking the stock turns the
## next card.

const CARD_ASPECT = 1.5 ## card height / width (mockup cards are 90x135)
## Horizontal gap between columns as a fraction of card width: the
## mockup's 10px gap per 90px card. Ten base cards with nine gaps
## span exactly 11 card widths.
const COLUMN_GAP_RATIO = 1.0 / 9.0
## Vertical overlap step between peak rows as a fraction of card
## height: the mockup's 68px step per 135px card.
const ROW_STEP_RATIO = 68.0 / 135.0
## Gap between the base row and the stock/waste row, as a fraction
## of card height: the mockup's 36px.
const STOCK_GAP_RATIO = 36.0 / 135.0
const MARGIN = 16.0
const TOP_MARGIN = 10.0
## Total board width in card widths: 10 pitches (card + gap) minus
## the trailing gap = 10 * (1 + 1/9) - 1/9.
const BOARD_WIDTH_IN_CARDS = 11.0
## Tableau slot counts, mirroring tripeaks_core's PEAK_CARDS /
## BASE_CARDS (also the counts the mockup draws).
const PEAK_CARDS = 18
const BASE_CARDS = 10
const CARD_BACK = "Back01.svg"

const CARD_SCENE = preload("res://tripeaks/card.tscn")

var core: Node = null

onready var board_area: Control = $VBox/BoardArea
onready var tableau: Control = $VBox/BoardArea/Tableau
onready var stock: Node = $VBox/BoardArea/Stock
onready var waste_card: TextureRect = $VBox/BoardArea/Waste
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

# Keyboard/gamepad navigation: list of the currently playable actions
# (base/peak cards plus the stock pile) that ui_* cycling walks.
var selection_actions := []
var selected_action_index := 0
var selection_seed := -2


func _ready() -> void:
	connect("resized", self, "refresh")
	if board_area != null:
		board_area.connect("resized", self, "refresh")
	if core == null:
		var own_core: Node = get_node_or_null("TriPeaksCore")
		if own_core == null:
			push_error("TriPeaksCore node missing - board.tscn should include it (see godot/board_games_godot3/rust).")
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


func bind_core(new_core: Node) -> void:
	if core == new_core:
		return
	core = new_core
	# Deferred: board_changed fires from inside a Rust core call, and
	# refresh() -> _rebuild_tableau() re-enters the core (gdnative
	# 0.11 rejects re-entrant borrows), which would drop every card
	# as its query returned null. Run it next idle frame instead.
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
	_compute_layout()
	_refresh_selection_actions()
	_rebuild_tableau()
	_sync_stock_waste()


## Fit the cards to the board area: width needs 11 card widths
## (ten base cards + gaps), height needs the three peak overlap
## steps plus two full cards and the stock gap.
func _compute_layout() -> void:
	var host: Control = board_area if board_area != null else self
	var fit_w: float = (host.rect_size.x - MARGIN * 2.0) / BOARD_WIDTH_IN_CARDS
	# Height in card widths: three row steps plus the base row and
	# the stock row (two full cards) plus the gap between them.
	var height_in_cards := CARD_ASPECT * (3.0 * ROW_STEP_RATIO + STOCK_GAP_RATIO + 2.0)
	fit_w = min(fit_w, (host.rect_size.y - TOP_MARGIN - MARGIN) / height_in_cards)
	card_w = max(fit_w, 24.0)
	card_h = card_w * CARD_ASPECT


## Position of peak card `index` (`peak * 6 + local`; local 0 = top,
## 1-2 = middle, 3-5 = lower) in board-area coordinates, matching
## the mockup: the top sits 1.5 pitches from the peak's left base
## edge, middles step one pitch each way, lowers half a pitch.
func _peak_position(index: int) -> Vector2:
	var peak := index / 6
	var local := index % 6
	var pitch := card_w * (1.0 + COLUMN_GAP_RATIO)
	var row_step := card_h * ROW_STEP_RATIO
	match local:
		0:
			return Vector2(MARGIN + pitch * (1.5 + 3.0 * peak), TOP_MARGIN)
		1, 2:
			return Vector2(MARGIN + pitch * (local + 3.0 * peak), TOP_MARGIN + row_step)
		_:
			return Vector2(
				MARGIN + pitch * (local - 2.5 + 3.0 * peak),
				TOP_MARGIN + 2.0 * row_step
			)


func _base_position(index: int) -> Vector2:
	var pitch := card_w * (1.0 + COLUMN_GAP_RATIO)
	var row_step := card_h * ROW_STEP_RATIO
	return Vector2(MARGIN + index * pitch, TOP_MARGIN + 3.0 * row_step)


## Rebuild the 28 tableau card nodes in draw order: peak tops first,
## then middles, lowers, and finally the base row on top, so
## overlapping cards read like the mockup. Removed cards leave an
## empty spot (their absence is what uncovers the cards above).
func _rebuild_tableau() -> void:
	if tableau == null:
		return
	for child in tableau.get_children():
		tableau.remove_child(child)
		child.queue_free()
	# Index order already walks each peak top -> middle -> lower,
	# which is also the z order the overlapping rows need.
	for index in PEAK_CARDS:
		_add_tableau_card(core.peak_card(index), _peak_position(index), _core_bool(core.peak_playable(index)), "_on_peak_card_input", "peak", index)
	for index in BASE_CARDS:
		_add_tableau_card(core.base_card(index), _base_position(index), _core_bool(core.base_playable(index)), "_on_base_card_input", "base", index)


func _add_tableau_card(info, pos: Vector2, playable, handler: String, action_type: String, index: int) -> void:
	if info == null or info.empty():
		return
	var card: TextureRect = CARD_SCENE.instance()
	card.rect_min_size = Vector2.ZERO
	card.set_anchors_preset(Control.PRESET_TOP_LEFT)
	card.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	card.grow_vertical = Control.GROW_DIRECTION_BEGIN
	card.mouse_filter = Control.MOUSE_FILTER_STOP
	card.setup(info, CARD_BACK)
	card.set_highlighted(playable)
	card.set_selected(_is_selected_action(action_type, index))
	card.connect("gui_input", self, handler, [index])
	tableau.add_child(card)
	card.rect_size = Vector2(card_w, card_h)
	card.rect_position = pos


func _sync_stock_waste() -> void:
	var row_step := card_h * ROW_STEP_RATIO
	var row_y := TOP_MARGIN + 3.0 * row_step + card_h + card_h * STOCK_GAP_RATIO
	var center_x := MARGIN + BOARD_WIDTH_IN_CARDS * card_w / 2.0
	var gap := card_w * COLUMN_GAP_RATIO
	if stock != null:
		stock.rect_position = Vector2(center_x - card_w - gap / 2.0, row_y)
		stock.rect_size = Vector2(card_w, card_h)
		stock.set_state(_core_bool(core.can_draw_stock()), _core_int(core.stock_count()))
		stock.set_selected(_is_selected_action("stock", -1))
	if waste_card != null:
		var top = core.waste_top()
		waste_card.visible = top != null and not top.empty()
		if top != null and not top.empty():
			waste_card.setup(top, CARD_BACK)
		waste_card.rect_position = Vector2(center_x + gap / 2.0, row_y)
		waste_card.rect_size = Vector2(card_w, card_h)


func _is_click(event: InputEvent) -> bool:
	if not (event is InputEventMouseButton):
		return false
	var mb := event as InputEventMouseButton
	return mb.pressed and mb.button_index == BUTTON_LEFT and not mb.doubleclick


func _same_action(a: Dictionary, b: Dictionary) -> bool:
	if a.empty() or b.empty():
		return false
	return str(a.get("type", "")) == str(b.get("type", "")) and int(a.get("index", -1)) == int(b.get("index", -1))


func _current_action() -> Dictionary:
	if selected_action_index >= 0 and selected_action_index < selection_actions.size():
		return selection_actions[selected_action_index]
	return {}


## Rebuild the playable-action list (base cards, peak cards, stock)
## and keep the cursor on the same action across refreshes when the
## deal seed did not change.
func _refresh_selection_actions() -> void:
	var deal_seed := _core_int(core.get_seed())
	var previous := _current_action() if selection_seed == deal_seed else {}
	selection_seed = deal_seed
	selection_actions.clear()
	for index in range(BASE_CARDS):
		if _core_bool(core.base_playable(index)):
			selection_actions.append({"type": "base", "index": index})
	for index in range(PEAK_CARDS):
		if _core_bool(core.peak_playable(index)):
			selection_actions.append({"type": "peak", "index": index})
	if _core_bool(core.can_draw_stock()):
		selection_actions.append({"type": "stock", "index": -1})

	selected_action_index = 0
	if selection_actions.empty() or previous.empty():
		return
	for index in range(selection_actions.size()):
		if _same_action(selection_actions[index], previous):
			selected_action_index = index
			return


func _is_selected_action(action_type: String, index: int) -> bool:
	return _same_action(_current_action(), {"type": action_type, "index": index})


func _cycle_selection(direction: int) -> void:
	if selection_actions.empty():
		return
	selected_action_index = wrapi(selected_action_index + direction, 0, selection_actions.size())
	refresh()


func _activate_selection() -> void:
	var action := _current_action()
	if core == null or action.empty():
		return
	var action_type := str(action.get("type", ""))
	var index := int(action.get("index", -1))
	var played := false
	if action_type == "stock":
		played = core.click_stock()
	elif action_type == "base":
		played = core.click_base(index)
	elif action_type == "peak":
		played = core.click_peak(index)
	if played:
		sound_player.play_place()


func _on_peak_card_input(event: InputEvent, index: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.click_peak(index):
		sound_player.play_place()


func _on_base_card_input(event: InputEvent, index: int) -> void:
	if core == null or not _is_click(event):
		return
	if core.click_base(index):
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
		return
	# Keyboard/gamepad play: arrows, d-pad and left stick cycle
	# through the playable actions (ui_left/right/up/down), Enter /
	# Space / A button activates the selected one. While a modal
	# panel is open its own controls keep the input.
	if seed_panel != null and seed_panel.visible:
		return
	if game_over_panel != null and game_over_panel.visible:
		return
	var handled := true
	if event.is_action_pressed("ui_left") or event.is_action_pressed("ui_up"):
		_cycle_selection(-1)
	elif event.is_action_pressed("ui_right") or event.is_action_pressed("ui_down"):
		_cycle_selection(1)
	elif event.is_action_pressed("ui_accept") or event.is_action_pressed("ui_select"):
		_activate_selection()
	elif event is InputEventKey and event.pressed and not event.echo:
		match event.scancode:
			KEY_TAB:
				_cycle_selection(1)
			KEY_S:
				if core.click_stock():
					sound_player.play_place()
			KEY_U, KEY_BACKSPACE:
				core.undo()
			KEY_N:
				_on_new_game()
			_:
				handled = false
	else:
		handled = false
	if handled:
		get_viewport().set_input_as_handled()


## bool()/int() fail on null in Godot 3; a bound core's GDNative script
## may not be attached when refresh runs during the parent's _ready (or
## inside a signal handler while Rust holds its borrow), so treat a null
## query as false/0 instead of erroring.
func _core_bool(value) -> bool:
	return value != null and bool(value)


func _core_int(value) -> int:
	return 0 if value == null else int(value)
