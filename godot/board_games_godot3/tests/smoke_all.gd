extends SceneTree
## Headless smoke test for the Godot 3 board_games port: instantiates
## every game board scene, checks the GDNative core node is present and
## answers a couple of queries, then quits 0/1. Run:
##   godot-3 --no-window --path godot/board_games_godot3 -s res://tests/smoke_all.gd

var failures := 0


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _check_scene(path: String, core_path: String, deal_seed: int) -> void:
	var loaded = load(path)
	var packed: PackedScene = loaded if loaded is PackedScene else null
	_check(packed != null, path + " loads")
	if packed == null:
		return
	var scene: Node = packed.instance()
	root.add_child(scene)
	yield(self, "idle_frame")
	var core: Node = scene.get_node(core_path)
	_check(core != null, path + " has core at " + core_path)
	if core == null:
		scene.queue_free()
		return
	core.new_game(deal_seed)
	_check(int(core.get_seed()) == deal_seed, path + " new_game(seed) stores seed")
	_check(int(core.stock_count()) > 0, path + " stock dealt")
	scene.queue_free()
	yield(self, "idle_frame")


func _initialize() -> void:
	_check_scene("res://klondike/board.tscn", "KlondikeCore", 42)
	_check_scene("res://spider/board.tscn", "SpiderCore", 42)
	_check_scene("res://golf/board.tscn", "GolfCore", 42)
	_check_scene("res://tripeaks/board.tscn", "TriPeaksCore", 42)
	_check_scene("res://chess/board.tscn", "BoardView/ChessCore", 42)

	var main_loaded = load("res://main.tscn")
	_check(main_loaded != null, "res://main.tscn (checkers) loads")
	if main_loaded != null:
		var main: Node = main_loaded.instance()
		root.add_child(main)
		yield(self, "idle_frame")
		var checkers_core: Node = main.get_node("CheckersCore")
		_check(checkers_core != null, "checkers has CheckersCore")
		main.queue_free()
		yield(self, "idle_frame")

	print("smoke_all: %d failures" % failures)
	quit(1 if failures > 0 else 0)