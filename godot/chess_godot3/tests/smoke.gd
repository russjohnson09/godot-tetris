extends Node

# Asset-free smoke test for the ChessCore GDNative class; runs on
# the headless ("Server") Godot 3.6 binary without imported assets.
# Logical coordinates: (file, rank), rank 0 = Black's back rank,
# rank 7 = White's back rank — so the White e-pawn sits at (4, 6).

var failures = 0


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _ready():
	yield(get_tree(), "idle_frame")
	var core = $ChessCore
	_check(core != null, "ChessCore node present")
	if core == null:
		get_tree().quit(1)
		return

	_check(core.get_app_state() == "menu", "starts in menu state")
	_check(core.game_mode_human() == 1, "game_mode_human is 1")
	_check(core.human_side_white() == 0, "human_side_white is 0")

	# Two-player game: human vs human.
	core.start_game(core.game_mode_human(), core.human_side_white(), 1)
	_check(core.get_app_state() == "playing", "start_game enters playing state")
	_check(core.get_current_color() == "white", "white moves first")
	_check(core.get_piece_name(4, 7) == "white_king", "white king at (4, 7)")
	_check(core.get_piece_name(4, 1) == "black_pawn", "black pawn at (4, 1)")
	_check(core.get_move_number() == 1, "move number starts at 1")
	_check(core.can_player_move(), "player can move at game start")

	# Select the White e-pawn and push it two squares.
	_check(not core.click_square(4, 6), "clicking the e-pawn selects, does not move")
	_check(core.get_selected_file() == 4, "selected file is e")
	_check(core.get_selected_rank() == 6, "selected rank is the pawn row")
	_check(core.get_destination_count() == 2, "e-pawn has 2 destinations")
	_check(core.click_square(4, 4), "e-pawn double push is applied")
	_check(core.has_last_move(), "a last move exists")
	_check(core.get_last_move_to_file() == 4 and core.get_last_move_to_rank() == 4,
		"last move landed two squares up")
	_check(core.get_current_color() == "black", "black to move after the push")
	_check(core.get_piece_name(4, 4) == "white_pawn", "white pawn on its new square")

	_check(core.undo_move(), "undo works")
	_check(core.get_current_color() == "white", "white to move after undo")
	_check(core.get_piece_name(4, 6) == "white_pawn", "pawn back after undo")

	core.return_to_menu()
	_check(core.get_app_state() == "menu", "return_to_menu goes back to menu")

	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)
