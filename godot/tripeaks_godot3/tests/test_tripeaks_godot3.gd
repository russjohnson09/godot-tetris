extends Node

var failures = 0


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _key(scancode):
	var event = InputEventKey.new()
	event.pressed = true
	event.echo = false
	event.scancode = scancode
	return event


func _joypad(button_index):
	var event = InputEventJoypadButton.new()
	event.pressed = true
	event.button_index = button_index
	return event


func _joypad_axis(axis, axis_value):
	var event = InputEventJoypadMotion.new()
	event.axis = axis
	event.axis_value = axis_value
	return event


func _ready():
	yield(get_tree(), "idle_frame")
	var packed = load("res://main.tscn")
	_check(packed != null, "main.tscn loads")
	if packed == null:
		get_tree().quit(1)
		return

	var main = packed.instance()
	get_tree().root.add_child(main)
	var core = main.get_node("TriPeaksCore")
	_check(core != null, "TriPeaksCore node present")
	if core == null:
		get_tree().quit(1)
		return

	yield(get_tree(), "idle_frame")
	_check(main.tableau != null, "main scene builds tableau UI")
	_check(main.tableau.get_child_count() == 28, "tableau UI contains 28 cards")
	_check(main.stock_card.visible, "stock card is visible after deal")
	_check(main.waste_card.visible, "waste card is visible after deal")
	_check(not main.seed_label.visible, "seed label is hidden at 480 px")
	_check(Input.get_mouse_mode() == Input.MOUSE_MODE_HIDDEN, "mouse cursor is hidden")
	_check(main.sound_player != null and main.sound_player.place_player != null, "card sound player is ready")

	core.new_game(42)
	var peak_count = 0
	for index in range(18):
		if not core.peak_card(index).empty():
			peak_count += 1
	_check(peak_count == 18, "peaks have 18 cards after deal")

	var base_count = 0
	for index in range(10):
		if not core.base_card(index).empty():
			base_count += 1
	_check(base_count == 10, "base row has 10 cards after deal")
	_check(core.stock_count() == 23, "stock has 23 cards after deal")
	_check(core.remaining() == 28, "28 tableau cards remain")
	_check(core.get_moves_made() == 0, "move counter starts at 0")
	_check(not core.is_won() and not core.is_lost(), "fresh deal is playable")
	_check(core.can_draw_stock(), "stock can draw after deal")
	_check(not core.can_undo(), "cannot undo before any move")
	_check(core.get_seed() == 42, "get_seed reports the dealt seed")

	var top = core.waste_top()
	_check(not top.empty(), "waste top card present after deal")
	_check(str(top.get("svg", "")).ends_with(".svg"), "waste card dictionary has SVG filename")
	_check(top.get("face_up", false) == true, "waste card is face up")
	_check(core.peak_exposed(0) == false, "peak top starts covered")
	_check(core.peak_card(0).get("face_up", true) == false, "covered peak renders face-down")
	_check(core.base_card(0).get("face_up", false) == true, "base card is face up")
	_check(not core.click_peak(0), "click_peak on covered card fails")

	_check(core.click_stock(), "click_stock draws a card")
	_check(core.stock_count() == 22, "stock shrinks on draw")
	_check(core.get_moves_made() == 1, "move counter increments on draw")
	_check(core.can_undo(), "can undo after draw")
	_check(core.undo(), "undo reverses the draw")
	_check(core.stock_count() == 23, "stock restored after undo")
	_check(core.get_moves_made() == 0, "move counter restored after undo")

	main.refresh()
	_check(not main.selection_actions.empty(), "keyboard selection actions available")
	var selected_tableau_card = false
	for child in main.tableau.get_children():
		if child.selected:
			selected_tableau_card = true
	_check(selected_tableau_card, "selected tableau card is visibly marked")
	var action_count = main.selection_actions.size()
	var initial_index = main.selected_action_index
	main._input(_key(KEY_RIGHT))
	_check(main.selected_action_index == (initial_index + 1) % action_count, "right arrow advances keyboard selection")
	main._input(_key(KEY_LEFT))
	_check(main.selected_action_index == initial_index, "left arrow reverses keyboard selection")
	main._input(_joypad(JOY_DPAD_RIGHT))
	_check(main.selected_action_index == (initial_index + 1) % action_count, "gamepad d-pad right advances selection")
	main._input(_joypad(JOY_DPAD_LEFT))
	_check(main.selected_action_index == initial_index, "gamepad d-pad left reverses selection")
	main._input(_joypad_axis(JOY_AXIS_0, 1.0))
	_check(main.selected_action_index == (initial_index + 1) % action_count, "gamepad left stick right advances selection")
	main._input(_joypad_axis(JOY_AXIS_0, -1.0))
	_check(main.selected_action_index == initial_index, "gamepad left stick left reverses selection")
	var moves_before_button = core.get_moves_made()
	main._input(_joypad(JOY_BUTTON_0))
	_check(core.get_moves_made() == moves_before_button + 1, "gamepad A activates the selected action")
	main._input(_key(KEY_U))
	_check(core.get_moves_made() == moves_before_button, "U undoes the gamepad action")
	var moves_before_enter = core.get_moves_made()
	main._input(_key(KEY_ENTER))
	_check(core.get_moves_made() == moves_before_enter + 1, "Enter activates the selected action")
	var place_audio = main.sound_player.place_player
	_check(place_audio.stream != null, "successful action assigns a card sound")
	_check(place_audio.stream is AudioStreamSample, "card sound is an imported WAV sample")
	_check(main.sound_player.PLACE_SOUNDS.find(place_audio.stream) >= 0, "card sound uses a place variant")
	_check(place_audio.playing, "successful action plays a card sound")
	main._input(_key(KEY_U))
	_check(core.get_moves_made() == moves_before_enter, "U undoes the keyboard action")
	place_audio.stop()
	main._input(_key(KEY_S))
	_check(core.get_moves_made() == moves_before_enter + 1, "S draws from the stock")
	_check(place_audio.playing, "stock draw plays a card sound")
	main._input(_key(KEY_BACKSPACE))
	_check(core.get_moves_made() == moves_before_enter, "Backspace undoes the stock draw")

	var moves = 0
	var guard = 0
	while guard < 30:
		guard += 1
		var moved = false
		for index in range(10):
			if core.base_playable(index) and core.click_base(index):
				moved = true
				break
		if not moved:
			for index in range(18):
				if core.peak_playable(index) and core.click_peak(index):
					moved = true
					break
		if not moved:
			break
		moves += 1
	_check(moves > 0, "at least one legal tableau move for seed 42")
	_check(core.remaining() == 28 - moves, "each move removes a tableau card")
	_check(core.get_moves_made() == moves, "move counter tracks tableau moves")

	core.new_game(77)
	_check(core.get_seed() == 77, "get_seed updates on new game")
	var first_waste = str(core.waste_top().get("svg", ""))
	core.new_game(77)
	_check(str(core.waste_top().get("svg", "")) == first_waste, "same seed deals same waste top")

	main.queue_free()
	yield(get_tree(), "idle_frame")
	if failures == 0:
		print("ok - all tripeaks godot3 checks passed")
		get_tree().quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		get_tree().quit(1)
