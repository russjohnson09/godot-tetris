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
	press.button_index = BUTTON_LEFT
	press.pressed = true
	press.position = pos
	press.global_position = pos
	Input.parse_input_event(press)
	var release := InputEventMouseButton.new()
	release.button_index = BUTTON_LEFT
	release.pressed = false
	release.position = pos
	release.global_position = pos
	Input.parse_input_event(release)


func _run() -> void:
	root.size = Vector2(1280, 900)
	var packed := load("res://chess/board.tscn") as PackedScene
	var main := packed.instance()
	root.add_child(main)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = main.get_node("BoardView/ChessCore")
	var view: Node2D = main.get_node("BoardView")
	view.position = Vector2(100, 100)

	core.start_game(core.game_mode_human(), core.human_side_white(), 2)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	# e2 = logical (4,6); unflipped display == logical; cell 80.
	var e2 := view.position + Vector2(4 * 80 + 40, 6 * 80 + 40)
	var e4 := view.position + Vector2(4 * 80 + 40, 4 * 80 + 40)

	_click(e2)
	yield(self, "idle_frame")
	_check(int(core.get_selected_file()) == 4 and int(core.get_selected_rank()) == 6,
		"click selects e2 pawn")
	_check(core.get_destination_count() == 2, "selection shows 2 destinations")

	_click(e4)
	yield(self, "idle_frame")
	_check(str(core.get_piece_name(4, 4)) == "white_pawn", "click moves pawn to e4")
	_check(str(core.get_current_color()) == "black", "black to move after click-move")

	if failures == 0:
		print("ok - mouse click checks passed")
		quit(0)
	else:
		quit(1)
