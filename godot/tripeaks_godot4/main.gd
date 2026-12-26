extends Control

const CARD_ASPECT = 1.5
const COLUMN_GAP_RATIO = 1.0 / 9.0
const ROW_STEP_RATIO = 68.0 / 135.0
const STOCK_GAP_RATIO = 36.0 / 135.0
const MARGIN = 10.0
const TOP_MARGIN = 6.0
const SEED_LABEL_MIN_WIDTH = 640.0
const HELP_HEIGHT = 24.0
const BOARD_WIDTH_IN_CARDS = 11.0
const PEAK_CARDS = 18
const BASE_CARDS = 10
const CARD_BACK = "Back01.svg"
const CARD_SCENE = preload("res://card.tscn")

@onready var core = $TriPeaksCore
@onready var felt = $Felt
@onready var topbar = $TopBar
@onready var board_area = $BoardArea
@onready var tableau = $BoardArea/Tableau
@onready var stock_card = $BoardArea/StockCard
@onready var waste_card = $BoardArea/WasteCard
@onready var undo_button = $TopBar/UndoButton
@onready var moves_label = $TopBar/MovesLabel
@onready var stock_label = $TopBar/StockLabel
@onready var seed_label = $TopBar/SeedLabel
@onready var game_over_panel = $GameOverPanel
@onready var result_label = $GameOverPanel/ResultLabel
@onready var help_label = $HelpLabel
@onready var sound_player = $SoundPlayer

var selection_actions = []
var selected_action_index = 0
var selection_seed = -2

var card_w = 42.0
var card_h = card_w * CARD_ASPECT


func _ready():
	Input.set_mouse_mode(Input.MOUSE_MODE_HIDDEN)
	_configure_audio_output()
	core.board_changed.connect(_on_board_changed)
	core.game_over.connect(_on_game_over)
	resized.connect(_on_resized)
	$TopBar/NewGameButton.pressed.connect(_on_new_game)
	undo_button.pressed.connect(_on_undo)
	stock_card.gui_input.connect(_on_stock_input)
	_layout_chrome()
	core.new_game(0)
	refresh()


func _on_board_changed():
	call_deferred("refresh")


func _layout_chrome():
	var width = size.x
	var height = size.y
	seed_label.visible = width >= SEED_LABEL_MIN_WIDTH
	felt.position = Vector2.ZERO
	felt.size = Vector2(width, height)
	topbar.position = Vector2(4, 2)
	topbar.size = Vector2(width - 8, 32)
	board_area.position = Vector2(0, 36)
	board_area.size = Vector2(width, max(40, height - 36 - HELP_HEIGHT))
	help_label.position = Vector2(0, max(0, height - HELP_HEIGHT))
	help_label.size = Vector2(width, HELP_HEIGHT)
	tableau.position = Vector2.ZERO
	tableau.size = board_area.size
	game_over_panel.position = Vector2.ZERO
	game_over_panel.size = Vector2(width, height)
	result_label.position = Vector2(0, height * 0.34)
	result_label.size = Vector2(width, 90)


func _on_resized():
	_layout_chrome()
	refresh()


func refresh():
	if core == null or board_area == null:
		return
	undo_button.disabled = not core.can_undo()
	moves_label.text = "Moves: %d" % core.get_moves_made()
	stock_label.text = "Stock: %d" % core.stock_count()
	var deal_seed = core.get_seed()
	seed_label.text = "Seed: %d" % deal_seed if deal_seed >= 0 else ""
	_compute_layout()
	_refresh_selection_actions()
	_rebuild_tableau()
	_sync_stock_waste()


func _compute_layout():
	var fit_w = (board_area.size.x - MARGIN * 2.0) / BOARD_WIDTH_IN_CARDS
	var height_in_cards = CARD_ASPECT * (3.0 * ROW_STEP_RATIO + STOCK_GAP_RATIO + 2.0)
	fit_w = min(fit_w, (board_area.size.y - TOP_MARGIN - MARGIN) / height_in_cards)
	card_w = max(fit_w, 20.0)
	card_h = card_w * CARD_ASPECT


func _peak_position(index):
	var peak = int(index / 6)
	var local = index % 6
	var pitch = card_w * (1.0 + COLUMN_GAP_RATIO)
	var row_step = card_h * ROW_STEP_RATIO
	if local == 0:
		return Vector2(MARGIN + pitch * (1.5 + 3.0 * peak), TOP_MARGIN)
	elif local == 1 or local == 2:
		return Vector2(MARGIN + pitch * (local + 3.0 * peak), TOP_MARGIN + row_step)
	return Vector2(MARGIN + pitch * (local - 2.5 + 3.0 * peak), TOP_MARGIN + 2.0 * row_step)


func _base_position(index):
	var pitch = card_w * (1.0 + COLUMN_GAP_RATIO)
	var row_step = card_h * ROW_STEP_RATIO
	return Vector2(MARGIN + index * pitch, TOP_MARGIN + 3.0 * row_step)


func _rebuild_tableau():
	for child in tableau.get_children():
		tableau.remove_child(child)
		child.queue_free()
	for index in range(PEAK_CARDS):
		_add_tableau_card(core.peak_card(index), _peak_position(index), core.peak_playable(index), _on_peak_card_input.bind(index), index, "peak")
	for index in range(BASE_CARDS):
		_add_tableau_card(core.base_card(index), _base_position(index), core.base_playable(index), _on_base_card_input.bind(index), index, "base")


func _add_tableau_card(info, pos, playable, handler, index, action_type):
	if info.is_empty():
		return
	var card = CARD_SCENE.instantiate()
	card.mouse_filter = Control.MOUSE_FILTER_STOP
	card.setup(info, CARD_BACK)
	card.set_highlighted(playable)
	card.set_selected(_is_selected_action(action_type, index))
	card.gui_input.connect(handler)
	tableau.add_child(card)
	card.position = pos
	card.size = Vector2(card_w, card_h)


func _sync_stock_waste():
	var row_step = card_h * ROW_STEP_RATIO
	var row_y = TOP_MARGIN + 3.0 * row_step + card_h + card_h * STOCK_GAP_RATIO
	var center_x = MARGIN + BOARD_WIDTH_IN_CARDS * card_w / 2.0
	var gap = card_w * COLUMN_GAP_RATIO

	stock_card.visible = core.can_draw_stock()
	stock_card.position = Vector2(center_x - card_w - gap / 2.0, row_y)
	stock_card.size = Vector2(card_w, card_h)
	if stock_card.visible:
		stock_card.setup({"face_up": false, "svg": CARD_BACK}, CARD_BACK)
	stock_card.set_selected(_is_selected_action("stock", -1))

	var top = core.waste_top()
	waste_card.visible = not top.is_empty()
	waste_card.position = Vector2(center_x + gap / 2.0, row_y)
	waste_card.size = Vector2(card_w, card_h)
	if not top.is_empty():
		waste_card.setup(top, CARD_BACK)


func _configure_audio_output():
	var requested = OS.get_environment("TRIPEAKS_AUDIO_DEVICE")
	if requested == "":
		return
	for device in AudioServer.get_output_device_list():
		var device_name = str(device)
		if device_name == requested or device_name.begins_with(requested):
			AudioServer.set_output_device(device_name)
			return


func _same_action(a, b):
	if a.is_empty() or b.is_empty():
		return false
	return str(a.get("type", "")) == str(b.get("type", "")) and int(a.get("index", -1)) == int(b.get("index", -1))


func _current_action():
	if selected_action_index >= 0 and selected_action_index < selection_actions.size():
		return selection_actions[selected_action_index]
	return {}


func _refresh_selection_actions():
	var deal_seed = core.get_seed()
	var previous = _current_action() if selection_seed == deal_seed else {}
	selection_seed = deal_seed
	selection_actions.clear()
	for index in range(BASE_CARDS):
		if core.base_playable(index):
			selection_actions.append({"type": "base", "index": index})
	for index in range(PEAK_CARDS):
		if core.peak_playable(index):
			selection_actions.append({"type": "peak", "index": index})
	if core.can_draw_stock():
		selection_actions.append({"type": "stock", "index": -1})

	selected_action_index = 0
	if selection_actions.is_empty() or previous.is_empty():
		return
	for index in range(selection_actions.size()):
		if _same_action(selection_actions[index], previous):
			selected_action_index = index
			return


func _is_selected_action(action_type, index):
	return _same_action(_current_action(), {"type": action_type, "index": index})


func _cycle_selection(direction):
	if selection_actions.is_empty():
		return
	selected_action_index = wrapi(selected_action_index + direction, 0, selection_actions.size())
	refresh()


func _activate_selection():
	var action = _current_action()
	if core == null or action.is_empty():
		return
	var action_type = str(action.get("type", ""))
	var index = int(action.get("index", -1))
	if action_type == "stock":
		_try_stock()
	elif action_type == "base":
		_try_base(index)
	elif action_type == "peak":
		_try_peak(index)


func _input(event):
	if core == null or not (event is InputEventKey):
		return
	if not event.pressed or event.echo:
		return

	var key = event.keycode
	var handled = true
	if key == KEY_LEFT or key == KEY_UP:
		_cycle_selection(-1)
	elif key == KEY_RIGHT or key == KEY_DOWN or key == KEY_TAB:
		_cycle_selection(1)
	elif key == KEY_ENTER or key == KEY_KP_ENTER or key == KEY_SPACE:
		_activate_selection()
	elif key == KEY_S:
		_try_stock()
	elif key == KEY_U or key == KEY_BACKSPACE:
		core.undo()
	elif key == KEY_N:
		_on_new_game()
	elif key == KEY_ESCAPE:
		get_tree().quit()
	else:
		handled = false

	if handled:
		accept_event()


func _is_click(event):
	if not (event is InputEventMouseButton):
		return false
	return event.pressed and event.button_index == MOUSE_BUTTON_LEFT and not event.double_click


func _play_place_sound():
	if sound_player != null:
		sound_player.play_place()


func _try_peak(index):
	if core != null and core.click_peak(index):
		_play_place_sound()
		return true
	return false


func _try_base(index):
	if core != null and core.click_base(index):
		_play_place_sound()
		return true
	return false


func _try_stock():
	if core != null and core.click_stock():
		_play_place_sound()
		return true
	return false


func _on_peak_card_input(event, index):
	if _is_click(event):
		_try_peak(index)


func _on_base_card_input(event, index):
	if _is_click(event):
		_try_base(index)


func _on_stock_input(event):
	if _is_click(event):
		_try_stock()


func _on_new_game():
	if core != null:
		game_over_panel.visible = false
		core.new_game(0)


func _on_undo():
	if core != null:
		core.undo()


func _on_game_over(won):
	var message = "You win!" if won else "No more moves."
	result_label.text = "%s\n\nN new game   Esc quit" % message
	game_over_panel.visible = true
