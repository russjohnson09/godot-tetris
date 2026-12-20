extends SceneTree
## Headless smoke test for the Klondike front-end: instantiates the
## real klondike/main.tscn, drives the KlondikeCore extension through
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
	var packed := load("res://klondike/main.tscn") as PackedScene
	_check(packed != null, "klondike/main.tscn loads")
	if packed == null:
		quit(1)
		return
	var main := packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame

	var core: Node = main.get_node("Board/KlondikeCore")
	_check(core != null, "KlondikeCore node present")
	if core == null:
		quit(1)
		return

	var seed := 12345
	core.new_game(seed)
	_check(not core.is_won() and not core.is_lost(), "seeded deal is playable")
	var steps := 0
	while not core.is_won() and not core.is_lost() and steps < 2000:
		if not core.autoplay_step():
			break
		steps += 1
	_check(steps > 0, "autoplay made at least one move")
	_check(core.is_won() or core.is_lost(), "game reached terminal state")
	var outcome := "won" if core.is_won() else "lost"
	print("seed %d: %s after %d moves" % [seed, outcome, core.get_moves_made()])

	# Determinism: same seed yields same outcome.
	var main2 := packed.instantiate()
	root.add_child(main2)
	await process_frame
	var core2 := main2.get_node("Board/KlondikeCore")
	core2.new_game(seed)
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
