extends SceneTree
## Headless smoke checks for the platformer. Run (after a one-time
## import so the `Player`/`Enemy`/`Hud` global classes and the
## PlatformerLevel GDExtension are registered):
##
##   godot --headless --path godot/platformer --import
##   godot --headless --path godot/platformer -s res://tests/test_platformer.gd
##
## Exits 0 when every check passes, 1 otherwise.

var _failures: int = 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	await _check_level_data()
	await _check_main_scene()
	if _failures == 0:
		print("PASS: all platformer checks passed")
		quit(0)
	else:
		push_error("FAIL: %d platformer check(s) failed" % _failures)
		quit(1)


func _expect(condition: bool, message: String) -> void:
	if condition:
		print("ok - ", message)
	else:
		_failures += 1
		push_error("FAIL - " + message)


func _check_level_data() -> void:
	if not ClassDB.class_exists("PlatformerLevel"):
		_expect(false, "PlatformerLevel GDExtension class is registered")
		return
	_expect(true, "PlatformerLevel GDExtension class is registered")

	var core = PlatformerLevel.new()
	_expect(core.level_count() == 1, "level_count() reports 1 level")
	var data: Dictionary = core.load_level(0)
	_expect(not data.is_empty(), "load_level(0) returns data")
	_expect(int(data.get("width", 0)) == 140, "level is 140 tiles wide")
	var cells: PackedByteArray = data.get("cells", PackedByteArray())
	_expect(cells.size() == int(data["width"]) * int(data["height"]),
		"cells array covers the whole grid (%d)" % cells.size())
	var spawn: Vector2i = data.get("player_spawn", Vector2i(-1, -1))
	_expect(spawn.x >= 0 and spawn.y >= 0, "player spawn marker exists")
	var enemies: Array = data.get("enemies", [])
	_expect(enemies.size() >= 5, "level has enemy spawns (%d)" % enemies.size())
	var enemy_kinds: Dictionary = {}
	for enemy in enemies:
		enemy_kinds[int(enemy["kind"])] = true
	_expect(enemy_kinds.size() == 4, "all four enemy kinds spawn (%d kinds)" % enemy_kinds.size())
	var platforms: Array = data.get("platforms", [])
	_expect(platforms.size() >= 2, "level has platform spawns (%d)" % platforms.size())
	var platform_kinds: Dictionary = {}
	for platform in platforms:
		platform_kinds[int(platform["kind"])] = true
	_expect(platform_kinds.has(1) and platform_kinds.has(2),
		"both horizontal and vertical platforms exist")
	_expect(data.get("goal", Vector2i(-1, -1)) != Vector2i(-1, -1), "goal marker exists")
	_expect(core.load_level(99).is_empty(), "out-of-range level returns empty dict")
	core.free()


func _check_main_scene() -> void:
	var packed: PackedScene = load("res://main.tscn")
	_expect(packed != null, "main.tscn loads")
	if packed == null:
		return
	var main: Node = packed.instantiate()
	root.add_child(main)
	# Let _ready run and a few physics frames settle.
	for i in range(10):
		await physics_frame
	var player = main.get_node_or_null("Player")
	_expect(player != null, "player node exists")
	if player != null:
		_expect(player is CharacterBody2D, "player is a CharacterBody2D")
		_expect(player.position.x > 0.0, "player was placed at spawn (%s)" % player.position)
	var enemies: int = main.get_node_or_null("Entities").get_child_count()
	_expect(enemies >= 5, "enemies were spawned (%d)" % enemies)
	var spawned_platforms: int = main.get_node_or_null("Platforms").get_child_count()
	_expect(spawned_platforms >= 2, "moving platforms were spawned (%d)" % spawned_platforms)
	var tile_map: TileMapLayer = main.get_node_or_null("Tiles") as TileMapLayer
	_expect(tile_map != null and tile_map.get_used_cells().size() > 100,
		"tile map has terrain cells (%d)" % (tile_map.get_used_cells().size() if tile_map else -1))
	main.queue_free()
