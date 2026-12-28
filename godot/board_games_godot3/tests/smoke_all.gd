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


# FirebaseAuth._ready spawns a detached refresh thread when a saved
# session exists; quitting while it runs lets the GDNative library
# unload under the live thread (an intermittent teardown segfault).
# Poll is_busy until the in-flight call drains — bounded by wall time
# so a hung network cannot hang the test.
func _wait_for_auth(auth: Node, timeout_ms: int = 10000) -> void:
	if auth == null:
		return
	var deadline: int = OS.get_ticks_msec() + timeout_ms
	while auth.is_busy() and OS.get_ticks_msec() < deadline:
		yield(self, "idle_frame")


# Chess is not a card game — ChessCore exposes start_game/app-state
# queries instead of new_game/seed/stock, so it gets its own check.
func _check_chess() -> void:
	var path := "res://chess/board.tscn"
	var loaded = load(path)
	var packed: PackedScene = loaded if loaded is PackedScene else null
	_check(packed != null, path + " loads")
	if packed == null:
		return
	var scene: Node = packed.instance()
	root.add_child(scene)
	yield(self, "idle_frame")
	var core: Node = scene.get_node("BoardView/ChessCore")
	_check(core != null, path + " has core at BoardView/ChessCore")
	if core == null:
		scene.queue_free()
		return
	core.start_game(core.game_mode_human(), core.human_side_white(), 1)
	yield(self, "idle_frame")
	_check(str(core.get_app_state()) == "playing",
			path + " start_game enters playing state")
	_check(not bool(core.is_game_over()), path + " fresh game is not over")
	scene.queue_free()
	yield(self, "idle_frame")


func _initialize() -> void:
	_check_scene("res://klondike/board.tscn", "KlondikeCore", 42)
	_check_scene("res://spider/board.tscn", "SpiderCore", 42)
	_check_scene("res://golf/board.tscn", "GolfCore", 42)
	_check_scene("res://tripeaks/board.tscn", "TriPeaksCore", 42)
	_check_chess()

	var main_loaded = load("res://main.tscn")
	_check(main_loaded != null, "res://main.tscn (checkers) loads")
	if main_loaded != null:
		var main: Node = main_loaded.instance()
		root.add_child(main)
		yield(self, "idle_frame")
		var checkers_core: Node = main.get_node("CheckersCore")
		_check(checkers_core != null, "checkers has CheckersCore")
		yield(_wait_for_auth(main.get_node_or_null("FirebaseAuth")), "completed")
		main.queue_free()
		yield(self, "idle_frame")

	print("smoke_all: %d failures" % failures)
	quit(1 if failures > 0 else 0)