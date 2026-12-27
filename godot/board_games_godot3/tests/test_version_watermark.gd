extends SceneTree
## Headless smoke test for the game-select build watermark: the
## reusable label reads application/config/version (dev locally),
## ignores mouse/touch input, and is instanced by both game-select
## scenes. Run:
##   godot --headless --path godot/board_games -s res://tests/test_version_watermark.gd

var failures := 0


func _init() -> void:
	yield(_run(), "completed")


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _instantiate(path: String) -> Node:
	var packed: PackedScene = load(path) as PackedScene
	if packed == null:
		return null
	var node: Node = packed.instance()
	root.add_child(node)
	return node


func _run() -> void:
	var watermark: Label = _instantiate("res://version_watermark.tscn") as Label
	_check(watermark != null, "version_watermark.tscn loads")
	if watermark != null:
		yield(self, "idle_frame")
		yield(self, "idle_frame")
		_check(watermark.text == "Build dev", "watermark shows the local dev build version")
		_check(watermark.mouse_filter == Control.MOUSE_FILTER_IGNORE, "watermark ignores mouse/touch input")

	for scene_path in ["res://game_select.tscn", "res://game_select_android.tscn"]:
		var menu_packed: PackedScene = load(scene_path) as PackedScene
		_check(menu_packed != null, "%s loads" % scene_path)
		if menu_packed == null:
			continue
		# Inspect the menu without entering it in the tree: entering two
		# menus starts two independent FirebaseAuth restore flows, which is
		# outside what this watermark test needs.
		var menu: Node = menu_packed.instance()
		var menu_watermark: Label = menu.get_node_or_null("VersionWatermark") as Label
		_check(menu_watermark != null, "%s instances the version watermark" % scene_path)
		if menu_watermark != null:
			_check(menu_watermark.mouse_filter == Control.MOUSE_FILTER_IGNORE, "%s watermark ignores input" % scene_path)
		menu.free()

	if failures == 0:
		print("ok - all version watermark checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)
