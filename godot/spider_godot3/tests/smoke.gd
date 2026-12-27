extends Node

# Asset-free smoke test for the SpiderCore GDNative class; runs on
# the headless ("Server") Godot 3.6 binary without imported assets.

var failures = 0


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _ready():
	yield(get_tree(), "idle_frame")
	var core = $SpiderCore
	_check(core != null, "SpiderCore node present")
	if core == null:
		get_tree().quit(1)
		return

	core.new_game(42)
	_check(core.get_seed() == 42, "seed is stored")
	_check(core.stock_count() == 50, "stock has 50 cards after deal")
	_check(core.tableau_len(0) == 6, "tableau column 0 has 6 cards")
	_check(core.tableau_len(9) == 5, "tableau column 9 has 5 cards")
	_check(not core.is_won(), "game is not won after deal")
	_check(not core.is_lost(), "game is not lost after deal")
	_check(not core.has_selection(), "nothing selected after deal")
	_check(core.can_draw_stock(), "stock can be dealt after deal")

	_check(core.click_stock(), "click_stock deals a row")
	_check(core.stock_count() == 40, "stock has 40 cards after deal")
	_check(core.tableau_len(0) == 7, "tableau column 0 has 7 cards after deal")

	_check(core.undo(), "stock deal can be undone")
	_check(core.stock_count() == 50, "stock restored after undo")
	_check(core.tableau_len(0) == 6, "tableau column 0 restored after undo")

	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)
