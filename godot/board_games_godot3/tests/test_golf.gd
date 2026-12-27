extends SceneTree
## Headless smoke test for the Golf front-end: instantiates the
## real golf/board.tscn, drives the GolfCore extension
## through a new_game / draw / move / undo cycle, and checks the
## board queries the GDScript board relies on. Run:
##   godot --headless --path godot/board_games -s res://golf/tests/test_golf.gd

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
	var packed := load("res://golf/board.tscn") as PackedScene
	_check(packed != null, "golf/board.tscn loads")
	if packed == null:
		quit(1)
		return
	var main := packed.instance()
	root.add_child(main)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = main.get_node("GolfCore")
	_check(core != null, "GolfCore node present")
	if core == null:
		quit(1)
		return

	# Fresh deal: 4 piles of 7 tableau cards (28 cards), 23 stock
	# cards (one of the 24 stock cards starts the waste).
	core.new_game(42)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	_check(core.num_piles() == 4, "four tableau piles")
	for index in range(4):
		_check(core.pile_len(index) == 7, "pile %d has 7 cards after deal" % index)
	_check(core.stock_count() == 23, "stock has 23 cards after deal")
	_check(core.waste_len() == 1, "waste starts with one card")
	_check(core.score() == 28, "28 tableau cards remain")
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
	var pile_top: Dictionary = core.pile_top(0)
	_check(not pile_top.empty(), "pile top card present after deal")
	_check(pile_top.get("face_up", false) == true, "pile cards are face up")
	_check(core.pile_card(0, 0).get("svg", "") != "", "buried pile card has svg filename")
	_check(core.pile_card(0, 7).empty(), "pile_card past the pile top is empty")
	_check(core.pile_card(-1, 0).empty(), "pile_card on a bad pile index is empty")

	# Illegal moves fail: out-of-range pile, and any in-range pile
	# whose top card is not rank-adjacent to the waste top.
	_check(not core.click_pile(-1), "click_pile on negative index fails")
	_check(not core.click_pile(4), "click_pile past the last pile fails")
	var unplayable := -1
	for index in range(4):
		if not core.pile_playable(index):
			unplayable = index
			break
	if unplayable >= 0:
		_check(not core.click_pile(unplayable), "click_pile on unplayable pile fails")
		_check(core.get_moves_made() == 0, "failed click does not count as a move")
	else:
		print("ok - (all four piles playable for seed 42; illegal-move check skipped)")

	# Draw from the stock: waste grows, move counter advances.
	_check(core.click_stock(), "click_stock draws a card")
	yield(self, "idle_frame")
	_check(core.stock_count() == 22, "stock shrinks on draw")
	_check(core.waste_len() == 2, "waste grows on draw")
	_check(core.get_moves_made() == 1, "move counter increments on draw")
	_check(core.can_undo(), "can undo after draw")

	# Undo restores the pre-draw state.
	_check(core.undo(), "undo reverses the draw")
	yield(self, "idle_frame")
	_check(core.stock_count() == 23, "stock restored after undo")
	_check(core.get_moves_made() == 0, "move counter restored after undo")

	# Play every currently legal pile move: each click_pile that
	# returns true must remove a tableau card and advance the move
	# counter. (Seed 42 is not asserted to open with a legal move;
	# if none exists this loop simply records zero moves.)
	var moves := 0
	var guard := 0
	while guard < 30:
		guard += 1
		var moved := false
		for index in range(4):
			if core.pile_playable(index) and core.click_pile(index):
				moved = true
				break
		if not moved:
			break
		moves += 1
		yield(self, "idle_frame")
	_check(core.score() == 28 - moves, "each move removes a tableau card")
	_check(core.get_moves_made() == moves, "move counter tracks pile moves")
	var empty_piles := 0
	for index in range(4):
		empty_piles += 7 - core.pile_len(index)
	_check(empty_piles == moves, "pile lengths track played cards")

	# A new game with the same seed deals identically.
	core.new_game(77)
	yield(self, "idle_frame")
	_check(core.get_seed() == 77, "get_seed updates on new game")
	var first_waste := str(core.waste_top().get("svg", ""))
	core.new_game(77)
	yield(self, "idle_frame")
	_check(str(core.waste_top().get("svg", "")) == first_waste, "same seed deals same waste top")

	if failures == 0:
		print("ok - all golf checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
