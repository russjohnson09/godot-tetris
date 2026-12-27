extends Node

# Asset-free smoke test for the TriPeaksCore GDNative class. Unlike
# test_tripeaks_godot3.gd it does not instance main.tscn, so it runs on the
# headless ("Server") Godot 3.6 binary without imported assets.

var failures = 0


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _ready():
	yield(get_tree(), "idle_frame")
	var core = $TriPeaksCore
	_check(core != null, "TriPeaksCore node present")
	if core == null:
		get_tree().quit(1)
		return

	core.new_game(42)
	_check(core.get_seed() == 42, "seed is stored")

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
	_check(not core.is_won(), "game is not won after deal")
	_check(not core.is_lost(), "game is not lost after deal")

	var drawn = 0
	while core.can_draw_stock() and core.click_stock():
		drawn += 1
	_check(drawn == 23, "all stock cards can be drawn")
	_check(core.waste_len() == 24, "waste has 24 cards after stock is empty")

	var undo_count = 0
	while core.can_undo() and core.undo():
		undo_count += 1
	_check(undo_count == 23, "all draws can be undone")
	_check(core.stock_count() == 23, "stock restored after undo")

	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)
