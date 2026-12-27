extends SceneTree
## Headless smoke test for the TriPeaks front-end: instantiates the
## real tripeaks/board.tscn, drives the TriPeaksCore extension
## through a new_game / draw / move / undo cycle, and checks the
## board queries the GDScript board relies on. Run:
##   godot --headless --path godot/board_games -s res://tripeaks/tests/test_tripeaks.gd

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _run() -> void:
	var packed := load("res://tripeaks/board.tscn") as PackedScene
	_check(packed != null, "tripeaks/board.tscn loads")
	if packed == null:
		quit(1)
		return
	var main := packed.instance()
	root.add_child(main)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = main.get_node("TriPeaksCore")
	_check(core != null, "TriPeaksCore node present")
	if core == null:
		quit(1)
		return

	# Fresh deal: 18 peak + 10 base tableau cards, 23 stock cards
	# (one of the 24 stock cards starts the waste).
	core.new_game(42)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var peak_count := 0
	for index in range(18):
		if not core.peak_card(index).empty():
			peak_count += 1
	_check(peak_count == 18, "peaks have 18 cards after deal")
	var base_count := 0
	for index in range(10):
		if not core.base_card(index).empty():
			base_count += 1
	_check(base_count == 10, "base row has 10 cards after deal")
	_check(core.stock_count() == 23, "stock has 23 cards after deal")
	_check(core.remaining() == 28, "28 tableau cards remain")
	_check(core.get_moves_made() == 0, "move counter starts at 0")
	_check(not core.is_won() and not core.is_lost(), "fresh deal is playable")
	_check(core.can_draw_stock(), "stock can draw after deal")
	_check(core.can_undo() == false, "cannot undo before any move")
	_check(core.get_seed() == 42, "get_seed reports the dealt seed")

	# Card dictionaries carry the fields the board renders.
	var top: Dictionary = core.waste_top()
	_check(not top.empty(), "waste top card present after deal")
	_check(str(top.get("svg", "")).ends_with(".svg"), "waste card dict has svg filename")
	_check(top.get("face_up", false) == true, "waste card is face up")

	# Peak tops start covered, so they render face-down and cannot
	# be clicked; base cards are always face-up.
	_check(core.peak_exposed(0) == false, "peak top starts covered")
	_check(core.peak_card(0).get("face_up", true) == false, "covered peak card renders face-down")
	_check(core.base_card(0).get("face_up", false) == true, "base card is face up")
	_check(not core.click_peak(0), "click_peak on covered card fails")
	_check(core.get_moves_made() == 0, "failed click does not count as a move")

	# Draw from the stock: waste grows, move counter advances.
	_check(core.click_stock(), "click_stock draws a card")
	yield(self, "idle_frame")
	_check(core.stock_count() == 22, "stock shrinks on draw")
	_check(core.get_moves_made() == 1, "move counter increments on draw")
	_check(core.can_undo(), "can undo after draw")

	# Undo restores the pre-draw state.
	_check(core.undo(), "undo reverses the draw")
	yield(self, "idle_frame")
	_check(core.stock_count() == 23, "stock restored after undo")
	_check(core.get_moves_made() == 0, "move counter restored after undo")

	# Play every currently legal tableau move: each click_base /
	# click_peak that returns true must remove a tableau card and
	# advance the move counter. Seed 42 always has at least one
	# legal opening move (verified against the core).
	var moves := 0
	var guard := 0
	while guard < 30:
		guard += 1
		var moved := false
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
		yield(self, "idle_frame")
	_check(moves > 0, "at least one legal tableau move for seed 42")
	_check(core.remaining() == 28 - moves, "each move removes a tableau card")
	_check(core.get_moves_made() == moves, "move counter tracks tableau moves")

	# A new game with the same seed deals identically.
	core.new_game(77)
	yield(self, "idle_frame")
	_check(core.get_seed() == 77, "get_seed updates on new game")
	var first_waste := str(core.waste_top().get("svg", ""))
	core.new_game(77)
	yield(self, "idle_frame")
	_check(str(core.waste_top().get("svg", "")) == first_waste, "same seed deals same waste top")

	if failures == 0:
		print("ok - all tripeaks checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
