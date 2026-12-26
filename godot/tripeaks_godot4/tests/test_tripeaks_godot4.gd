extends SceneTree

var failures = 0


func _initialize():
	call_deferred("_run")


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _key(keycode):
	var event = InputEventKey.new()
	event.pressed = true
	event.echo = false
	event.keycode = keycode
	return event


func _run():
	var packed = load("res://main.tscn")
	_check(packed != null, "main.tscn loads")
	if packed == null:
		quit(1)
		return

	var main = packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame

	var core = main.get_node("TriPeaksCore")
	_check(core != null, "TriPeaksCore node present")
	if core == null:
		quit(1)
		return

	_check(main.tableau != null, "main scene builds tableau UI")
	_check(main.tableau.get_child_count() == 28, "tableau UI contains 28 cards")
	_check(main.stock_card.visible, "stock card is visible after deal")
	_check(main.waste_card.visible, "waste card is visible after deal")
	_check(not main.seed_label.visible, "seed label is hidden at 480 px")
	var headless_display = DisplayServer.get_name() == "headless"
	_check(headless_display or Input.get_mouse_mode() == Input.MOUSE_MODE_HIDDEN, "mouse cursor is hidden on a real display")
	_check(main.sound_player != null and main.sound_player.place_player != null, "card sound player is ready")

	core.new_game(42)
	await process_frame
	await process_frame

	var peak_count = 0
	for index in range(18):
		if not core.peak_card(index).is_empty():
			peak_count += 1
	_check(peak_count == 18, "peaks have 18 cards after deal")

	var base_count = 0
	for index in range(10):
		if not core.base_card(index).is_empty():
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
	_check(not top.is_empty(), "waste top card present after deal")
	_check(str(top.get("svg", "")).ends_with(".svg"), "waste card dictionary has SVG filename")
	_check(top.get("face_up", false) == true, "waste card is face up")
	_check(core.peak_exposed(0) == false, "peak top starts covered")
	_check(core.peak_card(0).get("face_up", true) == false, "covered peak renders face-down")
	_check(core.base_card(0).get("face_up", false) == true, "base card is face up")
	_check(not core.click_peak(0), "click_peak on covered card fails")

	_check(core.click_stock(), "click_stock draws a card")
	await process_frame
	_check(core.stock_count() == 22, "stock shrinks on draw")
	_check(core.get_moves_made() == 1, "move counter increments on draw")
	_check(core.can_undo(), "can undo after draw")
	_check(core.undo(), "undo reverses the draw")
	await process_frame
	_check(core.stock_count() == 23, "stock restored after undo")
	_check(core.get_moves_made() == 0, "move counter restored after undo")

	main.refresh()
	_check(not main.selection_actions.is_empty(), "keyboard selection actions available")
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
	var moves_before_enter = core.get_moves_made()
	main._input(_key(KEY_ENTER))
	_check(core.get_moves_made() == moves_before_enter + 1, "Enter activates the selected action")
	var place_audio = main.sound_player.place_player
	_check(place_audio.stream != null, "successful action assigns a card sound")
	_check(place_audio.stream is AudioStreamWAV, "card sound is an imported WAV")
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
	place_audio.stop()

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
		await process_frame
	_check(moves > 0, "at least one legal tableau move for seed 42")
	_check(core.remaining() == 28 - moves, "each move removes a tableau card")
	_check(core.get_moves_made() == moves, "move counter tracks tableau moves")

	core.new_game(77)
	await process_frame
	_check(core.get_seed() == 77, "get_seed updates on new game")
	var first_waste = str(core.waste_top().get("svg", ""))
	core.new_game(77)
	await process_frame
	_check(str(core.waste_top().get("svg", "")) == first_waste, "same seed deals same waste top")

	main.queue_free()
	await process_frame
	if failures == 0:
		print("ok - all tripeaks godot4 checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
