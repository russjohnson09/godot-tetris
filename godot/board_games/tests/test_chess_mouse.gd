extends SceneTree
## Headless check that real mouse clicks reach the chess board:
## instantiates chess/board.tscn, starts a two-player game, and
## pushes InputEventMouseButton events through Input.parse_input_event
## to select the e2 pawn and play e2-e4. Guards against a full-rect
## Control swallowing clicks before BoardView._unhandled_input.
## Run:
##   godot --headless --path godot/board_games -s res://tests/test_chess_mouse.gd

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _click(pos: Vector2) -> void:
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.pressed = true
	press.position = pos
	press.global_position = pos
	Input.parse_input_event(press)
	var release := InputEventMouseButton.new()
	release.button_index = MOUSE_BUTTON_LEFT
	release.pressed = false
	release.position = pos
	release.global_position = pos
	Input.parse_input_event(release)


func _run() -> void:
	root.size = Vector2i(1280, 900)
	var packed := load("res://chess/board.tscn") as PackedScene
	var main := packed.instantiate()
	root.add_child(main)
	await process_frame
	await process_frame

	var core: Node = main.get_node("BoardView/ChessCore")
	var view: Node2D = main.get_node("BoardView")
	view.position = Vector2(100, 100)

	core.start_game(ChessCore.GAME_MODE_HUMAN, ChessCore.HUMAN_SIDE_WHITE, 2)
	await process_frame
	await process_frame

	# e2 = logical (4,6); unflipped display == logical. Cell size is
	# computed from the viewport by board.gd's layout pass, so derive
	# the click positions from it instead of assuming a fixed 80px.
	var cell: float = view.cell_size
	var e2 := view.position + Vector2(4 * cell + cell / 2.0, 6 * cell + cell / 2.0)
	var e4 := view.position + Vector2(4 * cell + cell / 2.0, 4 * cell + cell / 2.0)

	_click(e2)
	await process_frame
	_check(int(core.get_selected_file()) == 4 and int(core.get_selected_rank()) == 6,
		"click selects e2 pawn")
	_check(core.get_destination_count() == 2, "selection shows 2 destinations")

	_click(e4)
	await process_frame
	_check(String(core.get_piece_name(4, 4)) == "white_pawn", "click moves pawn to e4")
	_check(String(core.get_current_color()) == "black", "black to move after click-move")

	if failures == 0:
		print("ok - mouse click checks passed")
		quit(0)
	else:
		quit(1)
