extends SceneTree
## Headless smoke test for the Klondike front-end: instantiates the
## real klondike/board.tscn, drives the KlondikeCore extension through
## a seeded deal, plays to completion using autoplay, and verifies
## win/lose and move count.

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
	var main: Node = packed.instance()
	root.add_child(main)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = main.get_node("KlondikeCore")
	_check(core != null, "KlondikeCore node present")
	if core == null:
		quit(1)
		return

	# A deal the autoplay AI wins well inside the step cap under the
	# front-end's foundation-retreat rules (seed 12345 now needs
	# ~3100 moves, past the cap).
	var deal_seed := 151
	core.new_game(deal_seed)
	_check(not core.is_won() and not core.is_lost(), "seeded deal is playable")
	var steps := 0
	while not core.is_won() and not core.is_lost() and steps < 2000:
		if not core.autoplay_step():
			break
		steps += 1
	_check(steps > 0, "autoplay made at least one move")
	_check(core.is_won() or core.is_lost(), "game reached terminal state")
	var outcome: String = "won" if core.is_won() else "lost"
	print("seed %d: %s after %d moves" % [deal_seed, outcome, core.get_moves_made()])

	# Determinism: same seed yields same outcome.
	var main2: Node = packed.instance()
	root.add_child(main2)
	yield(self, "idle_frame")
	var core2 := main2.get_node("KlondikeCore")
	core2.new_game(deal_seed)
	var steps2 := 0
	while not core2.is_won() and not core2.is_lost() and steps2 < 2000:
		if not core2.autoplay_step():
			break
		steps2 += 1
	_check(core.is_won() == core2.is_won(), "same seed produces same win/loss outcome")
	_check(core.get_moves_made() == core2.get_moves_made(), "same seed produces same move count")

	if failures == 0:
		print("ok - seeded klondike playthrough passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
