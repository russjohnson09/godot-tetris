extends Node

# Asset-free smoke test for the KlondikeCore GDNative class; runs on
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
	var core = $KlondikeCore
	_check(core != null, "KlondikeCore node present")
	if core == null:
		get_tree().quit(1)
		return

	core.new_game(42)
	_check(core.get_seed() == 42, "seed is stored")
	_check(core.stock_count() == 24, "stock has 24 cards after deal")
	_check(core.tableau_len(0) == 1, "tableau pile 0 has 1 card")
	_check(core.tableau_len(6) == 7, "tableau pile 6 has 7 cards")
	_check(core.waste_len() == 0, "waste is empty after deal")
	_check(not core.is_won(), "game is not won after deal")
	_check(not core.is_lost(), "game is not lost after deal")
	_check(not core.has_selection(), "nothing selected after deal")

	_check(core.click_stock(), "click_stock draws a card")
	_check(core.stock_count() == 23, "stock has 23 cards after draw")
	_check(core.waste_len() == 1, "waste has 1 card after draw")

	_check(core.pick_waste(), "waste top card can be picked up")
	_check(core.has_selection(), "selection is active after pick")
	_check(core.get_selection()["kind"] == "waste", "selection reports waste")

	core.clear_selection()
	_check(not core.has_selection(), "selection cleared")

	_check(core.undo(), "draw can be undone")
	_check(core.stock_count() == 24, "stock restored after undo")

	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)
