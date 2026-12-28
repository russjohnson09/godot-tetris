extends SceneTree
## Bisect WHICH resource in the new scene triggers the VC4/gallium
## segfault on scene swap. Variant chosen via env STEP.

func _initialize() -> void:
	call_deferred("_run")


func _swap(node: Node) -> void:
	var cur = current_scene
	if cur:
		root.remove_child(cur)
		cur.free()
	root.add_child(node)
	current_scene = node


func _frames(n: int) -> void:
	for i in range(n):
		yield(self, "idle_frame")
		print("frame ", i, " alive")


func _run() -> void:
	var step = OS.get_environment("STEP")
	print("STEP=", step)

	var menu: PackedScene = load("res://game_select.tscn")
	root.add_child(menu.instance())
	current_scene = root.get_child(root.get_child_count() - 1)
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	print("menu up")

	match step:
		"empty":
			var c := Control.new()
			_swap(c)
		"felt":
			var c := Control.new()
			var tr := TextureRect.new()
			tr.texture = load("res://assets/textures/card_table_felt.png")
			tr.rect_size = Vector2(1024, 768)
			c.add_child(tr)
			_swap(c)
		"cards":
			var c := Control.new()
			var card_scn: PackedScene = load("res://tripeaks/card.tscn")
			for i in range(28):
				var card = card_scn.instance()
				card.rect_position = Vector2((i % 7) * 80, (i / 7) * 110)
				c.add_child(card)
			_swap(c)
		"font":
			var c := Control.new()
			var l := Label.new()
			l.add_font_override("font", load("res://fonts/imfell_56.tres"))
			l.text = "THE QUICK BROWN FOX 0123456789"
			c.add_child(l)
			_swap(c)
		"board_keep":
			var board: PackedScene = load("res://tripeaks/board.tscn")
			var nxt = board.instance()
			root.add_child(nxt)
			yield(self, "idle_frame")
			var cur = current_scene
			root.remove_child(cur)
			cur.free()
			current_scene = nxt
		"board_defer":
			var board: PackedScene = load("res://tripeaks/board.tscn")
			var cur = current_scene
			root.remove_child(cur)
			cur.free()
			for i in range(10):
				yield(self, "idle_frame")
			print("menu freed, settled; adding board")
			var nxt = board.instance()
			root.add_child(nxt)
			current_scene = nxt
		"board":
			change_scene_to(load("res://tripeaks/board.tscn"))
		"two_swaps":
			change_scene_to(load("res://game_select.tscn"))
			for i in range(5):
				yield(self, "idle_frame")
			print("alive after self-swap")
			change_scene_to(load("res://tripeaks/board.tscn"))
		_:
			print("unknown STEP")
			quit(2)
			return

	yield(_frames(10), "completed")
	print("DONE - no crash")
	quit(0)
