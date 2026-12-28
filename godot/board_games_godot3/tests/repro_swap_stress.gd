extends SceneTree
## Stress the scene-swap CMA exhaustion crash: ping-pong menu<->board
## repeatedly. Each swap frees one scene's GPU objects and allocates the
## other's — the transient peak is what blows the 256MB CMA heap.
## MODE=stress (default): immediate swaps. MODE=defer: free, settle 10
## frames, then instance — keeps peak BO usage low.

func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var menu: PackedScene = load("res://game_select.tscn")
	var board: PackedScene = load("res://tripeaks/board.tscn")
	var mode = OS.get_environment("MODE")
	if mode == "":
		mode = "stress"

	root.add_child(menu.instance())
	current_scene = root.get_child(root.get_child_count() - 1)
	for i in range(3):
		yield(self, "idle_frame")

	for r in range(8):
		print("round ", r, " -> board")
		if mode == "defer":
			var cur = current_scene
			root.remove_child(cur)
			cur.free()
			for i in range(10):
				yield(self, "idle_frame")
			var nxt = board.instance()
			root.add_child(nxt)
			current_scene = nxt
		else:
			change_scene_to(board)
		for i in range(3):
			yield(self, "idle_frame")
		print("round ", r, " -> menu")
		if mode == "defer":
			var cur2 = current_scene
			root.remove_child(cur2)
			cur2.free()
			for i in range(10):
				yield(self, "idle_frame")
			var nxt2 = menu.instance()
			root.add_child(nxt2)
			current_scene = nxt2
		else:
			change_scene_to(menu)
		for i in range(3):
			yield(self, "idle_frame")

	print("DONE - 8 rounds, no crash")
	quit(0)
