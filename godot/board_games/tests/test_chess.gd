extends SceneTree
## Headless smoke test for the chess front-end: instantiates the
## real chess/board.tscn, drives the ChessCore extension through
## select/move/undo cycles in two-player mode, checks the board
## queries the GDScript board relies on, and waits out one AI
## reply in AI mode. Run:
##   godot --headless --path godot/board_games -s res://tests/test_chess.gd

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
	var packed := load("res://chess/board.tscn") as PackedScene
	_check(packed != null, "chess/board.tscn loads")
	if packed == null:
		quit(1)
		return
	var main := packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame

	var core: Node = main.get_node("BoardView/ChessCore")
	_check(core != null, "ChessCore node present")
	if core == null:
		quit(1)
		return
	_check(ClassDB.class_exists("ChessCore"), "ChessCore class registered")

	# Start menu state: board queries still answer for the
	# initial position.
	_check(String(core.get_app_state()) == "menu", "starts in menu state")
	_check(String(core.get_piece_name(4, 6)) == "white_pawn", "e2 is a white pawn")
	_check(String(core.get_piece_name(4, 7)) == "white_king", "e1 is the white king")
	_check(String(core.get_piece_name(3, 0)) == "black_queen", "d8 is the black queen")
	_check(String(core.get_piece_name(7, 0)) == "black_rook", "h8 is a black rook")
	_check(String(core.get_piece_name(4, 4)) == "", "e5 is empty")
	_check(String(core.get_current_color()) == "white", "white moves first")
	_check(not core.is_board_flipped(), "board not flipped in menu")

	# Two-player game: e2-e4 then b7-b5.
	core.start_game(ChessCore.GAME_MODE_HUMAN, ChessCore.HUMAN_SIDE_WHITE, 2)
	await process_frame
	_check(String(core.get_app_state()) == "playing", "start_game enters playing")
	_check(String(core.get_status_text()).contains("White to move"), "status shows side to move")

	# Select the e2 pawn: two destinations (e3, e4).
	_check(not core.click_square(4, 6), "selecting e2 is not a move")
	_check(int(core.get_selected_file()) == 4 and int(core.get_selected_rank()) == 6, "e2 selected")
	_check(core.get_destination_count() == 2, "e2 pawn has 2 destinations")
	var saw_double := false
	for i in range(core.get_destination_count()):
		var dest: Dictionary = core.get_destination(i)
		if int(dest.get("to_file", -1)) == 4 and int(dest.get("to_rank", -1)) == 4:
			saw_double = true
	_check(saw_double, "e4 is among e2's destinations")

	# Play e2-e4.
	_check(core.click_square(4, 4), "e2-e4 applies")
	_check(String(core.get_current_color()) == "black", "black to move after e4")
	_check(core.has_last_move(), "last move recorded")
	_check(int(core.get_last_move_from_file()) == 4 and int(core.get_last_move_to_rank()) == 4,
		"last move is e2-e4")
	_check(String(core.get_piece_name(4, 4)) == "white_pawn", "pawn now on e4")
	_check(String(core.get_piece_name(4, 6)) == "", "e2 vacated")

	# Black replies b7-b5 (single push only from b7? b7 allows b6/b5).
	core.click_square(1, 1)
	_check(core.get_destination_count() == 2, "b7 pawn has 2 destinations")
	_check(core.click_square(1, 3), "b7-b5 applies")
	_check(String(core.get_current_color()) == "white", "white to move after b5")

	# Undo: one ply each in two-player mode.
	_check(core.undo_move(), "undo b5")
	_check(String(core.get_current_color()) == "black", "black to move after undo")
	_check(String(core.get_piece_name(1, 1)) == "black_pawn", "b7 pawn restored")
	_check(core.undo_move(), "undo e4")
	_check(String(core.get_current_color()) == "white", "white to move after second undo")
	_check(String(core.get_piece_name(4, 6)) == "white_pawn", "e2 pawn restored")

	# Promotion choice is only possible mid-promotion.
	_check(not core.is_promotion_pending(), "no promotion pending")
	_check(not core.choose_promotion("queen"), "choose_promotion fails with none pending")

	# Menu return and re-entry.
	core.return_to_menu()
	_check(String(core.get_app_state()) == "menu", "return_to_menu works")

	# AI mode as White: e2-e4, then the AI (Novice) must reply.
	core.start_game(ChessCore.GAME_MODE_AI, ChessCore.HUMAN_SIDE_WHITE, 1)
	await process_frame
	_check(String(core.get_app_state()) == "playing", "AI game enters playing")
	_check(not core.is_board_flipped(), "white-side AI game not flipped")
	core.click_square(4, 6)
	core.click_square(4, 4)
	_check(String(core.get_current_color()) == "black", "AI (black) to move")
	var replied := false
	for i in range(600):
		await process_frame
		if String(core.get_current_color()) == "white":
			replied = true
			break
	_check(replied, "AI replied within 600 frames")
	_check(core.has_last_move(), "AI move recorded as last move")
	_check(int(core.get_last_move_to_file()) >= 0, "AI move has a target")

	# Board flips when the human plays Black.
	core.return_to_menu()
	core.start_game(ChessCore.GAME_MODE_AI, ChessCore.HUMAN_SIDE_BLACK, 1)
	await process_frame
	_check(core.is_board_flipped(), "black-side AI game flips board")
	_check(String(core.get_current_color()) == "white", "AI (white) opens when human is black")

	if failures == 0:
		print("ok - all chess checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
