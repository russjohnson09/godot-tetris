extends Node

# Asset-free smoke test for the CheckersCore GDNative class; runs on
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
	var core = $CheckersCore
	_check(core != null, "CheckersCore node present")
	if core == null:
		get_tree().quit(1)
		return

	_check(core.get_app_state() == "menu", "starts in menu state")
	_check(core.get_light_type() == "human", "light starts human")
	_check(core.get_dark_type() == "human", "dark starts human")
	_check(not core.is_network_game(), "no network game at startup")

	# Local human-vs-human game.
	core.start_local_game()
	_check(core.get_app_state() == "playing", "local game enters playing state")
	_check(core.get_current_color() == "dark", "dark moves first")
	_check(core.get_piece_count("light") == 12, "12 light pieces")
	_check(core.get_piece_count("dark") == 12, "12 dark pieces")
	# Playable squares are odd file+rank; dark men sit on ranks 0-2,
	# light on 5-7.
	_check(core.get_piece_code(0, 1) == 3, "dark man at (0, 1)")
	_check(core.get_piece_code(0, 7) == 1, "light man at (0, 7)")
	_check(core.get_piece_code(0, 0) == 0, "light square empty")
	_check(core.get_piece_code(0, 3) == 0, "empty square mid-board")
	_check(core.can_player_move(), "local player can move")

	# Dark's opening: click_square selects (returns false), a second
	# click on a destination applies the hop (returns true).
	var moved = false
	for rank in range(8):
		for file in range(8):
			if moved:
				break
			if core.get_piece_code(file, rank) != 3:
				continue
			core.click_square(file, rank)
			if core.get_destination_count() > 0:
				var dest = core.get_destination(0)
				moved = core.click_square(dest["file"], dest["rank"])
		if moved:
			break
	_check(moved, "a dark opening step was applied")
	_check(core.has_last_move(), "a last move exists")
	_check(core.get_current_color() == "light", "light to move after dark's step")
	_check(core.get_moves_made() == 1, "one move made")

	_check(core.undo_move(), "undo works")
	_check(core.get_current_color() == "dark", "dark to move after undo")
	_check(core.get_moves_made() == 0, "move count reset after undo")

	_check(core.return_to_menu(), "return_to_menu succeeds")
	_check(core.get_app_state() == "menu", "back in menu state")

	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)
