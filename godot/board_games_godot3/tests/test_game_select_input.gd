extends SceneTree
## Headless check that the game-select menu can be driven by keyboard
## or gamepad:
##   - the project.godot [input] section defines the ui_* navigation
##     actions with both key and joypad bindings (the gamepad bindings
##     must exist even though no physical controller is plugged in);
##   - every game button is focusable (Button default), the page grabs
##     initial focus on the first game button, so arrows/d-pad move the
##     cursor and Enter/Space/gamepad A activates without a mouse.
## A synthetic joypad d-pad press must move focus. That requires the
## real input pipeline (a display/GLES2 context), so this test must run
## under Xvfb like the other Godot 3 tests, not bare headless:
##   xvfb-run -a godot --path godot/board_games_godot3 -s res://tests/test_game_select_input.gd
## Run:
##   xvfb-run -a godot --path godot/board_games_godot3 \
##     -s res://tests/test_game_select_input.gd --audio-driver Dummy

var failures := 0
var page: Control = null

## ui_* navigation actions that must exist with keyboard + gamepad.
const NAV_ACTIONS := ["ui_accept", "ui_cancel", "ui_left", "ui_right",
		"ui_up", "ui_down", "ui_select", "ui_focus_next", "ui_focus_prev"]
## (action, joypad button index) pairs from the project.godot defaults.
const JOYPAD_BINDINGS := {
	"ui_accept": 0,
	"ui_cancel": 1,
	"ui_select": 3,
	"ui_focus_next": 5,
	"ui_focus_prev": 4,
	"ui_left": 14,
	"ui_right": 15,
	"ui_up": 12,
	"ui_down": 13,
}


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _push_joypad(button_index: int) -> void:
	var press := InputEventJoypadButton.new()
	press.button_index = button_index
	press.pressed = true
	Input.parse_input_event(press)
	var release := InputEventJoypadButton.new()
	release.button_index = button_index
	release.pressed = false
	Input.parse_input_event(release)


func _push_key(scancode: int) -> void:
	var press := InputEventKey.new()
	press.scancode = scancode
	press.pressed = true
	Input.parse_input_event(press)
	var release := InputEventKey.new()
	release.scancode = scancode
	release.pressed = false
	Input.parse_input_event(release)


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	# 1. The [input] defaults: keyboard + gamepad on every nav action.
	for action in NAV_ACTIONS:
		_check(InputMap.has_action(action), "input: %s action exists" % action)
		if not InputMap.has_action(action):
			continue
		var has_key := false
		var has_joy := false
		for ev in InputMap.get_action_list(action):
			if ev is InputEventKey:
				has_key = true
			elif ev is InputEventJoypadButton or ev is InputEventJoypadMotion:
				has_joy = true
		_check(has_key, "input: %s has a keyboard binding" % action)
		_check(has_joy, "input: %s has a gamepad binding" % action)
	for action in JOYPAD_BINDINGS:
		var found := false
		for ev in InputMap.get_action_list(action):
			if ev is InputEventJoypadButton and ev.button_index == JOYPAD_BINDINGS[action]:
				found = true
		_check(found, "input: %s binds gamepad button %d" % [action, JOYPAD_BINDINGS[action]])

	# 2. The page: initial focus on the first game button.
	var packed: PackedScene = load("res://game_select.tscn")
	_check(packed != null, "menu: game_select.tscn loads")
	if packed == null:
		quit(1 if failures > 0 else 0)
		return
	page = packed.instance()
	root.add_child(page)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	var klondike: Button = page.get_node("Center/VBox/Columns/SinglePlayerColumn/KlondikeButton")
	var spider: Button = page.get_node("Center/VBox/Columns/SinglePlayerColumn/SpiderButton")
	_check(klondike.has_focus(), "menu: initial focus is on Klondike button")
	_check(klondike.focus_mode != Control.FOCUS_NONE,
			"menu: Klondike button is focusable")
	_check(spider.focus_mode != Control.FOCUS_NONE,
			"menu: Spider button is focusable")

	# 3. Gamepad d-pad moves focus (real input pipeline, i.e. Xvfb).
	_push_joypad(JOYPAD_BINDINGS["ui_down"])
	yield(self, "idle_frame")
	_check(spider.has_focus(), "menu: gamepad d-pad down moves focus to Spider")
	_push_key(KEY_UP)
	yield(self, "idle_frame")
	_check(klondike.has_focus(), "menu: keyboard up moves focus back to Klondike")

	# FirebaseAuth._ready spawns a detached refresh thread when a saved
	# session exists; quitting while it runs lets the GDNative library
	# unload under the live thread (an intermittent teardown segfault).
	# Poll is_busy until it drains — bounded by wall time.
	var auth: Node = page.get_node_or_null("FirebaseAuth")
	if auth != null:
		var deadline: int = OS.get_ticks_msec() + 10000
		while auth.is_busy() and OS.get_ticks_msec() < deadline:
			yield(self, "idle_frame")

	page.queue_free()
	yield(self, "idle_frame")

	if failures == 0:
		print("ok - game-select keyboard/gamepad input checks passed")
		quit(0)
	else:
		quit(1)