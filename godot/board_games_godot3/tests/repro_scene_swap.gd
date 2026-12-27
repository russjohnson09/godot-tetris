extends SceneTree
## Bisect the real-console scene-swap crash on the VC4/GLES2 driver:
## step A re-instances game_select (frees all menu GL resources, no
## new gdnlib), step B loads tripeaks/board.tscn (loads its gdnlib),
## step C swaps to it (creates the new scene's GL resources).

func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	print("step: load game_select")
	var menu: PackedScene = load("res://game_select.tscn")
	var page: Control = menu.instance()
	root.add_child(page)
	current_scene = page
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	print("step: swap game_select -> game_select (resource free+recreate)")
	change_scene_to(menu)
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	print("alive after self-swap")

	print("step: load tripeaks board.tscn (gdnlib load only)")
	var board: PackedScene = load("res://tripeaks/board.tscn")
	print("loaded: ", board)
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	print("alive after board.tscn load")

	print("step: swap menu -> tripeaks board")
	change_scene_to(board)
	for i in range(10):
		yield(self, "idle_frame")
		print("frame ", i, " alive")
	print("DONE - no crash")
	quit(0)
