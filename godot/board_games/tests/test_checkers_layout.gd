extends SceneTree
## Headless tests for the checkers playing-screen layout: the
## board must fill the vertical space between the HUD's top and
## bottom bars, the menu buttons must sit in a sidebar fully to
## the right of the board, every control must stay inside the
## viewport, the layout must recompute on resize, and the Game
## select button must end the session and switch to
## game_select.tscn. Run:
##   godot --headless --audio-driver Dummy --path godot/board_games \
##     -s res://tests/test_checkers_layout.gd

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


## Recompute the layout regions from the same inputs main.gd uses
## (viewport size, touch detection, the script's constants) so the
## exact-size checks hold whatever host the test runs on.
func _expected_board_pixels(inst: Node, viewport_size: Vector2) -> float:
	var os_name := OS.get_name()
	var touch: bool = os_name == "Android" or os_name == "iOS" \
		or DisplayServer.is_touchscreen_available()
	var margin: float = inst.MARGIN
	var top_height: float = inst.TOUCH_TOP_BAR_HEIGHT if touch else inst.TOP_BAR_HEIGHT
	var bottom_height: float = inst.TOUCH_BOTTOM_BAR_HEIGHT if touch else inst.BOTTOM_BAR_HEIGHT
	var sidebar_min: float = inst.TOUCH_SIDEBAR_MIN_WIDTH if touch else inst.SIDEBAR_MIN_WIDTH
	var sidebar_max: float = inst.TOUCH_SIDEBAR_MAX_WIDTH if touch else inst.SIDEBAR_MAX_WIDTH
	var sidebar_width: float = clampf(viewport_size.x * inst.SIDEBAR_WIDTH_RATIO, sidebar_min, sidebar_max)
	var area_width := viewport_size.x - sidebar_width - margin * 3.0
	var area_height := viewport_size.y - top_height - bottom_height - margin * 2.0
	return maxf(0.0, minf(area_width, area_height))


func _run() -> void:
	# Force a landscape window: height is the binding constraint
	# there, which is what "fill the vertical space" means. The
	# default headless window is square (the expand stretch mode
	# grows the height), where width binds instead.
	root.size = Vector2i(1280, 800)
	await process_frame

	var packed := load("res://main.tscn") as PackedScene
	if packed == null:
		print("FAIL - could not load main.tscn")
		quit(1)
		return
	var inst: Node = packed.instantiate()
	root.add_child(inst)
	await process_frame
	await process_frame

	var core: Node = inst.get_node("CheckersCore")
	var board: Node2D = inst.get_node("Board")
	var hud: Control = inst.get_node("UiLayer/Hud")
	if core == null or not ClassDB.class_exists("CheckersCore"):
		print("FAIL - CheckersCore extension missing; build rust/checkers/checkers_godot first")
		quit(1)
		return

	core.start_local_game()
	await process_frame
	await process_frame

	var viewport_size: Vector2 = root.get_visible_rect().size
	_check(viewport_size == Vector2(1280, 800), "landscape test viewport in place")

	var board_pixels: float = board.cell_size * 8.0
	var board_right := board.position.x + board_pixels
	var board_bottom := board.position.y + board_pixels

	_check(board_pixels > 0.0, "board has a positive size")
	_check(board.position.y >= 0.0 and board_bottom <= viewport_size.y + 0.5,
		"board vertical extent inside viewport")
	_check(board.position.x >= 0.0 and board_right <= viewport_size.x + 0.5,
		"board horizontal extent inside viewport")

	var expected_pixels := _expected_board_pixels(inst, viewport_size)
	_check(absf(board_pixels - expected_pixels) < 0.5,
		"board fills the available space (board %.2f, expected %.2f)" % [board_pixels, expected_pixels])
	# In landscape the vertical space is the binding constraint:
	# the board must span the full height between the bars.
	var touch: bool = OS.get_name() == "Android" or OS.get_name() == "iOS" \
		or DisplayServer.is_touchscreen_available()
	var top_height: float = inst.TOUCH_TOP_BAR_HEIGHT if touch else inst.TOP_BAR_HEIGHT
	var bottom_height: float = inst.TOUCH_BOTTOM_BAR_HEIGHT if touch else inst.BOTTOM_BAR_HEIGHT
	var margin: float = inst.MARGIN
	var expected_vertical: float = viewport_size.y - top_height - bottom_height - margin * 2.0
	_check(absf(board_pixels - expected_vertical) < 0.5,
		"board height fills the vertical space between the bars (%.2f of %.2f)" % [board_pixels, expected_vertical])
	# The old fixed layout drew a 512px board regardless of window
	# size; at 1280x800 the board must now be larger.
	_check(board_pixels > 512.0, "board grew past the old fixed 512px size")

	var menu_button: Button = hud.get_node("MenuButton")
	var game_select_button: Button = hud.get_node("GameSelectButton")
	var turn_label: Label = hud.get_node("TurnLabel")
	var message_label: Label = hud.get_node("MessageLabel")
	var hint_label: Label = hud.get_node("HintLabel")

	_check(menu_button.position.x >= board_right - 0.5,
		"menu button fully right of the board")
	_check(game_select_button.position.x >= board_right - 0.5,
		"game select button fully right of the board")
	_check(menu_button.position.x + menu_button.size.x <= viewport_size.x + 0.5,
		"menu button inside viewport")
	_check(game_select_button.position.x + game_select_button.size.x <= viewport_size.x + 0.5,
		"game select button inside viewport")
	_check(game_select_button.position.y >= menu_button.position.y + menu_button.size.y - 0.5,
		"game select button below menu button")
	_check(turn_label.position.y + turn_label.size.y <= board.position.y + 0.5,
		"turn label above the board")
	_check(message_label.position.y >= board_bottom - 0.5,
		"message label below the board")
	_check(hint_label.position.y + hint_label.size.y <= viewport_size.y + 0.5,
		"hint label inside viewport")
	_check(game_select_button.text == "Game select", "game select button labelled")

	# Resize (rotation analogue): the layout must recompute. In
	# portrait the width binds instead of the height.
	root.size = Vector2i(800, 1280)
	await process_frame
	await process_frame
	var portrait_size: Vector2 = root.get_visible_rect().size
	var portrait_pixels: float = board.cell_size * 8.0
	var portrait_expected := _expected_board_pixels(inst, portrait_size)
	_check(absf(portrait_pixels - portrait_expected) < 0.5,
		"layout recomputed on resize (board %.2f, expected %.2f)" % [portrait_pixels, portrait_expected])
	_check(menu_button.position.x >= board.position.x + portrait_pixels - 0.5,
		"menu button still right of the board after resize")

	# Game select: ends the local game and switches scenes. The
	# manually instanced main scene is not the tree's
	# current_scene, so it is not freed for us here the way the
	# real navigation frees it — but current_scene must become
	# the game-select page.
	root.size = Vector2i(1280, 800)
	var ok: bool = hud.request_exit_to_game_select()
	_check(ok, "request_exit_to_game_select returned true")
	_check(String(core.get_app_state()) == "menu", "session ended before scene switch")
	await process_frame
	await process_frame
	await process_frame
	_check(current_scene != null and current_scene.name == "GameSelect",
		"game select page became the current scene")

	if failures == 0:
		print("all checkers layout tests passed")
		quit(0)
	else:
		print("%d checkers layout test(s) failed" % failures)
		quit(1)
