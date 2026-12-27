extends SceneTree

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
	var main := packed.instance()
	root.add_child(main)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = main.get_node("BoardView/ChessCore")
	var view: Node2D = main.get_node("BoardView")

	# Menu state: core bound but app in menu — board still shows
	# the initial position pieces.
	var sprites := 0
	for c in view.get_children():
		if c is Sprite:
			sprites += 1
	_check(sprites == 32, "32 piece nodes after bind (got %d)" % sprites)

	core.start_game(core.game_mode_human(), core.human_side_white(), 2)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	# e2-e4 via core: pawn node should move e2 -> e4.
	core.click_square(4, 6)
	core.click_square(4, 4)
	yield(self, "idle_frame")

	var e4_piece = null
	var e2_piece = null
	for c in view.get_children():
		if c is Sprite:
			if c.logical_square == Vector2(4, 4):
				e4_piece = c
			if c.logical_square == Vector2(4, 6):
				e2_piece = c
	_check(e4_piece != null, "piece node on e4 after move")
	_check(e2_piece == null, "no piece node left on e2")
	if e4_piece != null:
		var expected: Vector2 = view._cell_center(Vector2(4, 4))
		_check(e4_piece.position.distance_to(expected) < 0.1, "e4 piece at cell center")
		_check(e4_piece.texture != null, "e4 piece has texture")

	# Undo: node should return to e2.
	core.undo_move()
	yield(self, "idle_frame")
	var back := false
	for c in view.get_children():
		if c is Sprite and c.logical_square == Vector2(4, 6):
			back = true
	_check(back, "piece node back on e2 after undo")

	if failures == 0:
		print("ok - all piece node checks passed")
		quit(0)
	else:
		quit(1)
