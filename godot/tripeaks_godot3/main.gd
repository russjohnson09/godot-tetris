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
const CardScript = preload("res://card.gd")
const SoundPlayerScript = preload("res://sound_player.gd")

var core = null
var felt = null
var topbar = null
var board_area = null
var tableau = null
var stock_card = null
var waste_card = null
var undo_button = null
var moves_label = null
var stock_label = null
var seed_label = null
var game_over_panel = null
var result_label = null
var help_label = null
var sound_player = null
var selection_actions = []
var selected_action_index = 0
var selection_seed = -2

var card_w = 42.0
var card_h = card_w * CARD_ASPECT


func _ready():
	Input.set_mouse_mode(Input.MOUSE_MODE_HIDDEN)
	_configure_audio_output()
	core = get_node("TriPeaksCore")
	_build_ui()
	core.connect("board_changed", self, "_on_board_changed")
	core.connect("game_over", self, "_on_game_over")
	connect("resized", self, "_on_resized")
	core.new_game(0)
	refresh()


func _build_ui():
	felt = TextureRect.new()
	felt.texture = load("res://assets/textures/card_table_felt.png")
	felt.expand = true
	felt.stretch_mode = TextureRect.STRETCH_SCALE
	felt.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(felt)

	sound_player = SoundPlayerScript.new()
	add_child(sound_player)

	topbar = HBoxContainer.new()
	topbar.add_constant_override("separation", 6)
	add_child(topbar)

	var title = Label.new()
	title.text = "TriPeaks"
	title.valign = Label.VALIGN_CENTER
	topbar.add_child(title)

	var new_game_button = Button.new()
	new_game_button.text = "New"
	new_game_button.rect_min_size = Vector2(58, 28)
	new_game_button.connect("pressed", self, "_on_new_game")
	topbar.add_child(new_game_button)

	undo_button = Button.new()
	undo_button.text = "Undo"
	undo_button.rect_min_size = Vector2(58, 28)
	undo_button.connect("pressed", self, "_on_undo")
	topbar.add_child(undo_button)

	moves_label = Label.new()
	moves_label.text = "Moves: 0"
	moves_label.valign = Label.VALIGN_CENTER
	topbar.add_child(moves_label)

	stock_label = Label.new()
	stock_label.text = "Stock: 0"
	stock_label.valign = Label.VALIGN_CENTER
	topbar.add_child(stock_label)

	seed_label = Label.new()
	seed_label.text = ""
	seed_label.valign = Label.VALIGN_CENTER
	topbar.add_child(seed_label)

	help_label = Label.new()
	help_label.text = "<-/D-pad select   Enter/A play   S stock   U undo   N new   Esc/B quit"
	help_label.align = Label.ALIGN_CENTER
	help_label.valign = Label.VALIGN_CENTER
	help_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(help_label)

	board_area = Control.new()
	add_child(board_area)

	tableau = Control.new()
	tableau.mouse_filter = Control.MOUSE_FILTER_IGNORE
	board_area.add_child(tableau)

	stock_card = CardScript.new()
	stock_card.connect("gui_input", self, "_on_stock_input")
	board_area.add_child(stock_card)

	waste_card = CardScript.new()
	waste_card.mouse_filter = Control.MOUSE_FILTER_IGNORE
	board_area.add_child(waste_card)

	game_over_panel = ColorRect.new()
	game_over_panel.color = Color(0, 0, 0, 0.72)
	game_over_panel.visible = false
	add_child(game_over_panel)

	result_label = Label.new()
	result_label.align = Label.ALIGN_CENTER
	result_label.valign = Label.VALIGN_CENTER
	result_label.text = "You win!"
	game_over_panel.add_child(result_label)

	_layout_chrome()


func _on_board_changed():
	call_deferred("refresh")


func _layout_chrome():
	var width = rect_size.x
	var height = rect_size.y
	seed_label.visible = width >= SEED_LABEL_MIN_WIDTH
	felt.rect_position = Vector2.ZERO
	felt.rect_size = Vector2(width, height)
	topbar.rect_position = Vector2(4, 2)
	topbar.rect_size = Vector2(width - 8, 32)
	board_area.rect_position = Vector2(0, 36)
	board_area.rect_size = Vector2(width, max(40, height - 36 - HELP_HEIGHT))
	help_label.rect_position = Vector2(0, max(0, height - HELP_HEIGHT))
	help_label.rect_size = Vector2(width, HELP_HEIGHT)
	tableau.rect_position = Vector2.ZERO
	tableau.rect_size = board_area.rect_size
	game_over_panel.rect_position = Vector2.ZERO
	game_over_panel.rect_size = Vector2(width, height)
	result_label.rect_position = Vector2(0, height * 0.34)
	result_label.rect_size = Vector2(width, 90)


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
	var fit_w = (board_area.rect_size.x - MARGIN * 2.0) / BOARD_WIDTH_IN_CARDS
	var height_in_cards = CARD_ASPECT * (3.0 * ROW_STEP_RATIO + STOCK_GAP_RATIO + 2.0)
	fit_w = min(fit_w, (board_area.rect_size.y - TOP_MARGIN - MARGIN) / height_in_cards)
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
		_add_tableau_card(core.peak_card(index), _peak_position(index), core.peak_playable(index), "_on_peak_card_input", index, "peak")
	for index in range(BASE_CARDS):
		_add_tableau_card(core.base_card(index), _base_position(index), core.base_playable(index), "_on_base_card_input", index, "base")


func _add_tableau_card(info, pos, playable, handler, index, action_type):
	if info.empty():
		return
	var card = CardScript.new()
	card.mouse_filter = Control.MOUSE_FILTER_STOP
	card.setup(info, CARD_BACK)
	card.set_highlighted(playable)
	card.set_selected(_is_selected_action(action_type, index))
	card.connect("gui_input", self, handler, [index])
	tableau.add_child(card)
	card.rect_position = pos
	card.rect_size = Vector2(card_w, card_h)


func _sync_stock_waste():
	var row_step = card_h * ROW_STEP_RATIO
	var row_y = TOP_MARGIN + 3.0 * row_step + card_h + card_h * STOCK_GAP_RATIO
	var center_x = MARGIN + BOARD_WIDTH_IN_CARDS * card_w / 2.0
	var gap = card_w * COLUMN_GAP_RATIO

	stock_card.visible = core.can_draw_stock()
	stock_card.rect_position = Vector2(center_x - card_w - gap / 2.0, row_y)
	stock_card.rect_size = Vector2(card_w, card_h)
	if stock_card.visible:
		stock_card.setup({"face_up": false, "svg": CARD_BACK}, CARD_BACK)
	stock_card.set_selected(_is_selected_action("stock", -1))

	var top = core.waste_top()
	waste_card.visible = not top.empty()
	waste_card.rect_position = Vector2(center_x + gap / 2.0, row_y)
	waste_card.rect_size = Vector2(card_w, card_h)
	if not top.empty():
		waste_card.setup(top, CARD_BACK)


func _configure_audio_output():
	var requested = OS.get_environment("TRIPEAKS_AUDIO_DEVICE")
	if requested == "":
		return
	for device in AudioServer.get_device_list():
		var device_name = str(device)
		if device_name == requested or device_name.begins_with(requested):
			AudioServer.set_device(device_name)
			return


func _same_action(a, b):
	if a.empty() or b.empty():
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
	if selection_actions.empty() or previous.empty():
		return
	for index in range(selection_actions.size()):
		if _same_action(selection_actions[index], previous):
			selected_action_index = index
			return


func _is_selected_action(action_type, index):
	return _same_action(_current_action(), {"type": action_type, "index": index})


func _cycle_selection(direction):
	if selection_actions.empty():
		return
	selected_action_index = wrapi(selected_action_index + direction, 0, selection_actions.size())
	refresh()


func _activate_selection():
	var action = _current_action()
	if core == null or action.empty():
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
	if core == null:
		return

	# The built-in ui_* actions bind keyboard and gamepad alike (d-pad
	# and left stick for ui_left/right/up/down, A for ui_accept, B for
	# ui_cancel), so action checks handle both device classes; S/U/N
	# stay keyboard-only shortcuts.
	var handled = true
	if event.is_action_pressed("ui_left") or event.is_action_pressed("ui_up"):
		_cycle_selection(-1)
	elif event.is_action_pressed("ui_right") or event.is_action_pressed("ui_down"):
		_cycle_selection(1)
	elif event.is_action_pressed("ui_accept") or event.is_action_pressed("ui_select"):
		_activate_selection()
	elif event.is_action_pressed("ui_cancel"):
		get_tree().quit()
	elif event is InputEventKey and event.pressed and not event.echo:
		var key = event.scancode
		if key == KEY_TAB:
			_cycle_selection(1)
		elif key == KEY_S:
			_try_stock()
		elif key == KEY_U or key == KEY_BACKSPACE:
			core.undo()
		elif key == KEY_N:
			_on_new_game()
		else:
			handled = false
	else:
		handled = false

	if handled:
		accept_event()


func _is_click(event):
	if not (event is InputEventMouseButton):
		return false
	return event.pressed and event.button_index == BUTTON_LEFT and not event.doubleclick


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
