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
	# Standalone board_view.tscn: should auto-start human
	# White vs AI Black.
	var packed := load("res://chess/board_view.tscn") as PackedScene
	_check(packed != null, "board_view.tscn loads")
	var view: Node2D = packed.instantiate()
	root.add_child(view)
	for i in range(5):
		await process_frame

	var core: Node = view.get_node_or_null("ChessCore")
	_check(core != null, "standalone scene has ChessCore child")
	if core == null:
		quit(1)
		return
	_check(String(core.get_app_state()) == "playing", "auto-started into playing (got %s)" % core.get_app_state())
	_check(String(core.get_current_color()) == "white", "white to move")
	_check(not core.is_white_ai(), "white is human")
	_check(core.is_black_ai(), "black is AI")
	_check(not core.is_board_flipped(), "board not flipped for white-side human")

	var sprites := 0
	for c in view.get_children():
		if c is Sprite2D:
			sprites += 1
	_check(sprites == 32, "32 piece nodes standalone (got %d)" % sprites)

	# Play e2-e4 and wait for the AI reply.
	core.click_square(4, 6)
	core.click_square(4, 4)
	var replied := false
	for i in range(600):
		await process_frame
		if String(core.get_current_color()) == "white":
			replied = true
			break
	_check(replied, "AI replied to e4")

	if failures == 0:
		print("ok - all standalone checks passed")
		quit(0)
	else:
		quit(1)
