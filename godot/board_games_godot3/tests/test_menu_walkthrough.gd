extends SceneTree
## Menu walkthrough: instance the game-select page, click each game
## button in order with real InputEventMouseButton events routed
## through the input pipeline, verify the game's scene becomes
## current_scene (and its GDNative core node is present), then swap
## back to the menu for the next game.
##
## Needs the GDNative libs in bin/ (./build.sh), the import cache
## (./import.sh once), and a display for the real input path — run via
## ./menu_walkthrough.sh, or under Xvfb like the other input tests:
##   xvfb-run -a godot3 --path godot/board_games_godot3 \
##     -s res://tests/test_menu_walkthrough.gd --audio-driver Dummy
##
## Note: all checks complete before quit(); Godot 3 can occasionally
## segfault during GDNative teardown after the result is already
## printed — that shutdown flake is not a test failure.

var failures := 0

## [name, button path under game_select.tscn, expected scene, core node].
const GAMES := [
	["Klondike", "Center/VBox/Columns/SinglePlayerColumn/KlondikeButton",
		"res://klondike/board.tscn", "KlondikeCore"],
	["Spider", "Center/VBox/Columns/SinglePlayerColumn/SpiderButton",
		"res://spider/board.tscn", "SpiderCore"],
	["TriPeaks", "Center/VBox/Columns/SinglePlayerColumn/TriPeaksButton",
		"res://tripeaks/board.tscn", "TriPeaksCore"],
	["Golf", "Center/VBox/Columns/SinglePlayerColumn/GolfButton",
		"res://golf/board.tscn", "GolfCore"],
	["Checkers", "Center/VBox/Columns/MultiplayerColumn/CheckersButton",
		"res://main.tscn", "CheckersCore"],
	["Chess", "Center/VBox/Columns/MultiplayerColumn/ChessButton",
		"res://chess/board.tscn", "BoardView/ChessCore"],
]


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
	yield(self, "idle_frame")
	var release := InputEventMouseButton.new()
	release.button_index = BUTTON_LEFT
	release.pressed = false
	release.position = pos
	release.global_position = pos
	Input.parse_input_event(release)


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


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var menu: PackedScene = load("res://game_select.tscn")
	_check(menu != null, "menu: game_select.tscn loads")
	if menu == null:
		quit(1)
		return
	var page: Control = menu.instance()
	root.add_child(page)
	current_scene = page
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	for game in GAMES:
		var name: String = game[0]
		var button: Button = page.get_node_or_null(game[1])
		_check(button != null, "menu: %s button exists" % name)
		if button == null:
			continue
		_check(button.visible and button.focus_mode != Control.FOCUS_NONE,
				"menu: %s button is visible and focusable" % name)

		# Real click through the input pipeline -> _on_*_pressed ->
		# change_scene_to (which completes on a deferred frame).
		_click(button.get_global_rect().get_center())
		for _i in range(6):
			yield(self, "idle_frame")

		var scene: Node = current_scene
		_check(scene != page, "%s: click left the menu" % name)
		if scene == page:
			continue
		_check(scene.filename == game[2],
				"%s: %s is the current scene" % [name, game[2]])
		var core: Node = scene.get_node_or_null(game[3])
		_check(core != null, "%s: core node %s present" % [name, game[3]])

		# Swap back to the menu for the next game.
		change_scene_to(load("res://game_select.tscn"))
		for _i in range(6):
			yield(self, "idle_frame")
		page = current_scene
		_check(page != null and page.filename == "res://game_select.tscn",
				"menu: back at game_select after %s" % name)
		if page == null:
			break

	yield(_wait_for_auth(page.get_node_or_null("FirebaseAuth") if page != null else null),
			"completed")

	if failures == 0:
		print("ok - menu walkthrough clicked every game and returned")
		quit(0)
	else:
		print("menu walkthrough: %d failures" % failures)
		quit(1)
