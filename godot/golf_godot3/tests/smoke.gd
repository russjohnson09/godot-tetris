extends Node

# Asset-free smoke test for the GolfCore GDNative class; runs on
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
	var core = $GolfCore
	_check(core != null, "GolfCore node present")
	if core == null:
		get_tree().quit(1)
		return

	_check(core.num_piles() == 4, "num_piles reports 4 tableau piles")

	core.new_game(42)
	_check(core.get_seed() == 42, "seed is stored")
	_check(core.stock_count() == 23, "stock has 23 cards after deal")
	_check(core.pile_len(0) == 7, "tableau pile 0 has 7 cards")
	_check(core.pile_len(3) == 7, "tableau pile 3 has 7 cards")
	_check(core.waste_len() == 1, "waste has 1 card after deal")
	_check(core.score() == 28, "score is 28 after deal")
	_check(not core.is_won(), "game is not won after deal")
	_check(not core.is_lost(), "game is not lost after deal")

	_check(core.click_stock(), "click_stock turns a card")
	_check(core.stock_count() == 22, "stock has 22 cards after draw")
	_check(core.waste_len() == 2, "waste has 2 cards after draw")

	_check(core.undo(), "draw can be undone")
	_check(core.stock_count() == 23, "stock restored after undo")

	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)
