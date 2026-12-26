extends SceneTree
## Headless smoke test for the Klondike front-end: instantiates the
## real klondike/board.tscn, drives the KlondikeCore extension through
## a draw/pick/undo cycle, and checks the board queries the GDScript
## board relies on. Run:
##   godot --headless --path godot/board_games -s res://tests/test_klondike.gd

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
	var packed := load("res://klondike/board.tscn") as PackedScene
	_check(packed != null, "klondike/board.tscn loads")
	if packed == null:
		quit(1)
		return
	var main := packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame

	var core: Node = main.get_node("KlondikeCore")
	_check(core != null, "KlondikeCore node present")
	if core == null:
		quit(1)
		return

	# Fresh deal: 7 tableau piles dealt 1..7 cards, stock has 24.
	var dealt := true
	for pile in 7:
		if core.tableau_len(pile) != pile + 1:
			dealt = false
	_check(dealt, "tableau piles dealt 1..7 cards")
	_check(core.stock_count() == 24, "stock has 24 cards")
	_check(core.waste_len() == 0, "waste empty at deal")
	_check(not core.is_won() and not core.is_lost(), "fresh deal is playable")
	_check(core.get_moves_made() == 0, "move counter starts at 0")

	# Tableau card queries return card dictionaries.
	var top0: Dictionary = core.tableau_card(0, 0)
	_check(top0.get("face_up", false) == true, "tableau top card is face up")
	_check(str(top0.get("svg", "")).ends_with(".svg"), "card dict has svg filename")

	# Draw one card, pick it up, then undo the draw.
	_check(core.click_stock(), "click_stock draws")
	_check(core.waste_len() == 1, "waste has 1 card after draw")
	_check(core.pick_waste(), "pick_waste selects waste top")
	_check(core.has_selection(), "selection active after pick")
	_check(core.get_selection().get("kind") == "waste", "selection kind is waste")
	_check(core.undo(), "undo reverses the draw")
	_check(core.waste_len() == 0, "waste empty again after undo")
	_check(not core.has_selection(), "selection cleared by undo")

	# Selection toggles off when picking the same source twice.
	core.click_stock()
	core.pick_waste()
	core.pick_waste()
	_check(not core.has_selection(), "re-picking waste toggles selection off")

	# Auto-foundations on a fresh deal moves 0 (nothing is an ace yet
	# in most deals; just verify it doesn't error and returns >= 0).
	var moved: int = core.auto_to_foundations()
	_check(moved >= 0, "auto_to_foundations returns a count")

	# New game resets the position.
	core.new_game(1)
	_check(core.stock_count() == 24 and core.waste_len() == 0, "new_game redeals")
	_check(core.get_moves_made() == 0, "new_game resets move counter")

	# Win path: the debug position is one foundation move from
	# winning; moving the King of Spades must end the game.
	var won_flag := [false]
	core.game_over.connect(func(won: bool) -> void: won_flag[0] = won)
	core.debug_one_move_from_win()
	_check(core.is_won() == false, "debug position not yet won")
	_check(core.foundation_len(0) == 12, "spades foundation at 12 cards")
	_check(core.pick_tableau(0, 0), "pick King of Spades from tableau")
	_check(core.drop_on_foundation(0), "King of Spades to spades foundation")
	_check(core.is_won(), "game is won after final move")
	_check(won_flag[0] == true, "game_over signal fired with won=true")

	# Autoplay: steps apply legal moves until the AI stops (won or
	# stuck). The debug position is one move from a win, so a fresh
	# deal's autoplay run should at least make progress without
	# erroring; on the debug position it must finish the game.
	core.debug_one_move_from_win()
	won_flag[0] = false
	var steps := 0
	while core.autoplay_step() and steps < 10:
		steps += 1
	_check(steps >= 1, "autoplay_step applies at least one move")
	_check(core.is_won(), "autoplay wins the debug position")
	_check(not core.autoplay_step(), "autoplay_step returns false when done")

	# Auto check: the top-bar button is offered only in the fully
	# open endgame (stock and waste empty, nothing face-down) and
	# finishes the deal by sweeping every card to the foundations.
	var auto_button: Button = main.get_node("VBox/TopBar/AutoCheckButton")
	_check(auto_button != null, "AutoCheckButton present in the top bar")
	if auto_button == null:
		quit(1)
		return
	core.new_game(7)
	_check(not core.can_auto_finish(), "fresh deal cannot auto-finish")
	_check(not auto_button.visible, "auto check hidden on a fresh deal")
	won_flag[0] = false
	core.debug_one_move_from_win()
	_check(core.can_auto_finish(), "open endgame can auto-finish")
	_check(auto_button.visible, "auto check offered in the open endgame")
	auto_button.pressed.emit()
	_check(core.is_won(), "auto check sweeps the last card to win")
	_check(won_flag[0] == true, "auto check win fires game_over")
	_check(not auto_button.visible, "auto check hides again once won")

	if failures == 0:
		print("ok - all klondike checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
