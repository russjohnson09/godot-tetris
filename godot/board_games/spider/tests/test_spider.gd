extends SceneTree
## Headless smoke test for the Spider Solitaire front-end: instantiates the
## real spider/board.tscn, drives the SpiderCore extension through
## a new_game / deal / move / undo cycle, and checks the board queries
## the GDScript board relies on. Run:
##   godot --headless --path godot/board_games -s res://spider/tests/test_spider.gd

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
	var packed := load("res://spider/board.tscn") as PackedScene
	_check(packed != null, "spider/board.tscn loads")
	if packed == null:
		quit(1)
		return
	var main := packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame

	var core: Node = main.get_node("SpiderCore")
	_check(core != null, "SpiderCore node present")
	if core == null:
		quit(1)
		return

	# Fresh deal: 10 tableau piles.
	core.new_game(1)
	await process_frame
	await process_frame

	var total_tableau_cards := 0
	for pile in range(10):
		total_tableau_cards += core.tableau_len(pile)
	_check(total_tableau_cards == 54, "tableau has 54 cards total after deal")
	_check(core.stock_count() > 0, "stock has cards after deal")
	_check(core.get_moves_made() == 0, "move counter starts at 0")
	_check(not core.is_won() and not core.is_lost(), "fresh deal is playable")
	_check(core.can_draw_stock(), "stock can draw after deal")

	# Top card of tableau 0 is face up.
	var top0: Dictionary = core.tableau_card(0, core.tableau_len(0) - 1)
	_check(top0.get("face_up", false) == true, "tableau 0 top card is face up")
	_check(str(top0.get("svg", "")).ends_with(".svg"), "card dict has svg filename")

	# Undo available before any move.
	_check(core.can_undo() == false, "cannot undo before any move")

	# Deal stock: one card per column.
	_check(core.click_stock(), "click_stock deals to each column")
	await process_frame
	_check(core.get_moves_made() == 1, "move counter increments on deal")
	_check(core.can_undo(), "can undo after deal")

	# Pick a tableau run and try dropping it on another column.
	var moved := false
	for pile in range(10):
		for start in range(0, core.tableau_len(pile)):
			var info: Dictionary = core.tableau_card(pile, start)
			if info.get("face_up", false):
				_check(core.pick_tableau(pile, start), "pick_tableau on pile %d start %d" % [pile, start])
				for dest in range(10):
					if dest != pile and core.drop_on_tableau(dest):
						moved = true
						break
				if moved:
					break
		if moved:
			break
	_check(moved, "able to move a tableau run between columns")

	# Undo moves back.
	_check(core.undo(), "undo reverses the move")
	_check(not core.has_selection(), "selection cleared after undo")

	# New game resets.
	core.new_game(2)
	await process_frame
	_check(core.get_moves_made() == 0, "new_game resets move counter")
	_check(core.can_draw_stock(), "stock can draw after new game")

	if failures == 0:
		print("ok - all spider checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
