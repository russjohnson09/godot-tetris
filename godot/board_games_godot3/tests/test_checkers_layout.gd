extends SceneTree
## Headless tests for the checkers playing-screen layout: the
## board must fill the full vertical space left of the right
## sidebar, the sidebar must hold the turn details, the menu
## buttons and the instructions fully to the right of the board
## and inside the viewport, the layout must recompute on resize,
## the New game button must reset a local game, the U key must
## not undo, and the Game select button must end the session and
## switch to game_select.tscn. Run:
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
		or OS.has_touchscreen_ui_hint()
	var margin: float = inst.MARGIN
	var sidebar_min: float = inst.TOUCH_SIDEBAR_MIN_WIDTH if touch else inst.SIDEBAR_MIN_WIDTH
	var sidebar_max: float = inst.TOUCH_SIDEBAR_MAX_WIDTH if touch else inst.SIDEBAR_MAX_WIDTH
	var sidebar_width: float = clamp(viewport_size.x * inst.SIDEBAR_WIDTH_RATIO, sidebar_min, sidebar_max)
	var area_width := viewport_size.x - sidebar_width - margin * 3.0
	var area_height := viewport_size.y - margin * 2.0
	return max(0.0, min(area_width, area_height))


## Play one legal move without knowing the checkers orientation:
## click each piece of the side to move until the core offers
## destinations, then click the first of them. Returns true once
## a move was applied.
func _play_one_move(core: Node) -> bool:
	var current := str(core.get_current_color())
	for file in range(8):
		for rank in range(8):
			var code: int = core.get_piece_code(int(file), int(rank))
			var role := "light" if code == 1 or code == 2 else "dark"
			if code == 0 or role != current:
				continue
			core.click_square(int(file), int(rank))
			if int(core.get_destination_count()) <= 0:
				continue
			var dest: Dictionary = core.get_destination(0)
			core.click_square(int(dest.get("file", -1)), int(dest.get("rank", -1)))
			return true
	return false


func _run() -> void:
	# Force a landscape window: height is the binding constraint
	# there, which is what "fill the vertical space" means. The
	# default headless window is square (the expand stretch mode
	# grows the height), where width binds instead.
	OS.window_size = Vector2(1280, 800)
	yield(self, "idle_frame")

	var packed := load("res://main.tscn") as PackedScene
	if packed == null:
		print("FAIL - could not load main.tscn")
		quit(1)
		return
	var inst: Node = packed.instance()
	root.add_child(inst)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var core: Node = inst.get_node("CheckersCore")
	var board: Node2D = inst.get_node("Board")
	var hud: Control = inst.get_node("UiLayer/Hud")
	if core == null or core.get_script() == null:
		print("FAIL - CheckersCore extension missing; build godot/board_games_godot3/rust first")
		quit(1)
		return

	core.start_local_game()
	yield(self, "idle_frame")
	yield(self, "idle_frame")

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
	_check(abs(board_pixels - expected_pixels) < 0.5,
		"board fills the available space (board %.2f, expected %.2f)" % [board_pixels, expected_pixels])
	# In landscape the vertical space is the binding constraint:
	# the board must span the full safe height (margins only).
	var margin: float = inst.MARGIN
	var expected_vertical: float = viewport_size.y - margin * 2.0
	_check(abs(board_pixels - expected_vertical) < 0.5,
		"board height fills the full vertical space (%.2f of %.2f)" % [board_pixels, expected_vertical])
	# The old fixed layout drew a 512px board regardless of window
	# size; at 1280x800 the board must now be larger.
	_check(board_pixels > 512.0, "board grew past the old fixed 512px size")

	var sidebar: VBoxContainer = hud.get_node("Sidebar")
	var turn_label: Label = hud.get_node("Sidebar/TurnLabel")
	var message_label: Label = hud.get_node("Sidebar/MessageLabel")
	var hint_label: Label = hud.get_node("Sidebar/HintLabel")
	var new_game_button: Button = hud.get_node("Sidebar/NewGameButton")
	var menu_button: Button = hud.get_node("Sidebar/MenuButton")
	var game_select_button: Button = hud.get_node("Sidebar/GameSelectButton")

	# Everything in the sidebar — turn details, buttons,
	# instructions — must sit fully right of the board and inside
	# the viewport. VBox children position relative to the
	# container, so compare global rects.
	for control in [turn_label, new_game_button, menu_button, game_select_button, hint_label]:
		var rect: Rect2 = control.get_global_rect()
		_check(rect.position.x >= board_right - 0.5,
			"%s fully right of the board" % control.name)
		_check(rect.end.x <= viewport_size.x + 0.5 and rect.end.y <= viewport_size.y + 0.5,
			"%s inside viewport" % control.name)
	_check(message_label.get_global_rect().position.x >= board_right - 0.5,
		"message label fully right of the board")
	_check(menu_button.get_global_rect().position.y > new_game_button.get_global_rect().position.y,
		"menu button below new game button")
	_check(game_select_button.get_global_rect().position.y > menu_button.get_global_rect().position.y,
		"game select button below menu button")
	_check(hint_label.get_global_rect().position.y > game_select_button.get_global_rect().position.y,
		"instructions below the buttons")
	_check(turn_label.get_global_rect().position.y < new_game_button.get_global_rect().position.y,
		"turn details above the buttons")
	_check(game_select_button.text == "Game select", "game select button labelled")
	_check(new_game_button.text == "New game", "new game button labelled")

	# The instructions must not advertise keyboard shortcuts:
	# new game is the button, undo is not a feature here, and the
	# Main menu button covers Esc.
	_check(not hint_label.text.find("[") != -1 and not hint_label.text.find("Esc") != -1
		and not hint_label.text.find("undo") != -1,
		"instructions free of keyboard shortcuts")

	# New game button: after a real move, pressing it resets the
	# move count and keeps playing.
	_check(_play_one_move(core), "played a legal move for the reset checks")
	yield(self, "idle_frame")
	var moves_after_play: int = core.get_moves_made()
	_check(moves_after_play == 1, "move registered (moves=%d)" % moves_after_play)

	# U must not undo: undo is no longer a feature of this screen.
	var u_key := InputEventKey.new()
	u_key.scancode = KEY_U
	u_key.pressed = true
	board._handle_key(u_key)
	yield(self, "idle_frame")
	_check(int(core.get_moves_made()) == 1, "U key does not undo")

	hud.request_new_game()
	yield(self, "idle_frame")
	_check(int(core.get_moves_made()) == 0 and str(core.get_app_state()) == "playing",
		"new game button resets the game")

	# Resize (rotation analogue): the layout must recompute. In
	# portrait the width binds instead of the height.
	OS.window_size = Vector2(800, 1280)
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	var portrait_size: Vector2 = root.get_visible_rect().size
	var portrait_pixels: float = board.cell_size * 8.0
	var portrait_expected := _expected_board_pixels(inst, portrait_size)
	_check(abs(portrait_pixels - portrait_expected) < 0.5,
		"layout recomputed on resize (board %.2f, expected %.2f)" % [portrait_pixels, portrait_expected])
	_check(menu_button.get_global_rect().position.x >= board.position.x + portrait_pixels - 0.5,
		"menu button still right of the board after resize")

	# Game select: ends the local game and switches scenes. The
	# manually instanced main scene is not the tree's
	# current_scene, so it is not freed for us here the way the
	# real navigation frees it — but current_scene must become
	# the game-select page.
	OS.window_size = Vector2(1280, 800)
	var ok: bool = hud.request_exit_to_game_select()
	_check(ok, "request_exit_to_game_select returned true")
	_check(str(core.get_app_state()) == "menu", "session ended before scene switch")
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	_check(current_scene != null and current_scene.name == "GameSelect",
		"game select page became the current scene")

	if failures == 0:
		print("all checkers layout tests passed")
		quit(0)
	else:
		print("%d checkers layout test(s) failed" % failures)
		quit(1)
