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
	var main := packed.instance()
	root.add_child(main)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = main.get_node("SpiderCore")
	_check(core != null, "SpiderCore node present")
	if core == null:
		quit(1)
		return

	# Fresh deal: 10 tableau piles.
	core.new_game(1)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var total_tableau_cards := 0
	for pile in range(10):
		total_tableau_cards += core.tableau_len(pile)
	_check(total_tableau_cards == 54, "tableau has 54 cards total after deal")
	_check(core.stock_count() > 0, "stock has cards after deal")
	_check(core.get_moves_made() == 0, "move counter starts at 0")
	_check(not core.is_won() and not core.is_lost(), "fresh deal is playable")
	_check(core.can_draw_stock(), "stock can draw after deal")

	# Tableau card queries return card dictionaries; the top card of
	# each pile is face up.
	var top0: Dictionary = core.tableau_card(0, core.tableau_len(0) - 1)
	_check(top0.get("face_up", false) == true, "tableau 0 top card is face up")
	_check(str(top0.get("svg", "")).ends_with(".svg"), "card dict has svg filename")

	# Undo available before any move.
	_check(core.can_undo() == false, "cannot undo before any move")

	# Deal stock: one card per column.
	_check(core.click_stock(), "click_stock deals to each column")
	yield(self, "idle_frame")
	_check(core.get_moves_made() == 1, "move counter increments on deal")
	_check(core.can_undo(), "can undo after deal")

	# Picking up: the top card of a pile is a single-card run (valid).
	var top_pile := 0
	var top_index: int = core.tableau_len(0) - 1
	_check(core.pick_tableau(top_pile, top_index), "pick_tableau on top card of pile 0")
	_check(core.has_selection(), "selection active after pick")
	var sel: Dictionary = core.get_selection()
	_check(sel.get("kind", "") == "tableau", "selection kind is tableau")
	_check(sel.get("pile", -1) == top_pile and sel.get("start", -1) == top_index, "selection source correct")

	# Dropping onto the same pile must fail (src == dest).
	_check(not core.drop_on_tableau(top_pile), "cannot drop onto the same pile")

	# Undoing the deal also clears the selection.
	_check(core.undo(), "undo reverses the deal")
	_check(not core.has_selection(), "selection cleared after undo")

	# Picking a face-down card must fail.
	_check(not core.pick_tableau(0, 0), "pick_tableau on face-down card fails")

	# New game resets.
	core.new_game(2)
	yield(self, "idle_frame")
	_check(core.get_moves_made() == 0, "new_game resets move counter")
	_check(core.can_draw_stock(), "stock can draw after new game")

	if failures == 0:
		print("ok - all spider checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
