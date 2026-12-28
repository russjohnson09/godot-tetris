extends SceneTree
## Verify keyboard/gamepad play on the TriPeaks board: parse real
## key/joypad events, cycle the selection, activate it, and check the
## core actually registered a move (or a stock draw).

func _initialize() -> void:
	call_deferred("_run")


func _key(scancode: int) -> void:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.scancode = scancode
		ev.pressed = pressed
		Input.parse_input_event(ev)


func _joy(button: int) -> void:
	for pressed in [true, false]:
		var ev := InputEventJoypadButton.new()
		ev.button_index = button
		ev.pressed = pressed
		Input.parse_input_event(ev)


func _dump(b, tag: String, core: Node) -> void:
	var parts := []
	for a in b.selection_actions:
		parts.append(str(a.get("type", "?"), a.get("index", -1)))
	print(tag, " idx=", b.selected_action_index,
		" list=[", PoolStringArray(parts).join(","), "]",
		" moves=", int(core.get_moves_made()), " stock=", int(core.stock_count()))


func _run() -> void:
	var board: PackedScene = load("res://tripeaks/board.tscn")
	var b = board.instance()
	root.add_child(b)
	current_scene = b
	for i in range(5):
		yield(self, "idle_frame")

	var failures := 0
	var core: Node = b.get_node("TriPeaksCore")
	_dump(b, "start", core)

	if b.selection_actions.size() == 0:
		print("FAIL: no playable actions listed")
		failures += 1

	var n: int = b.selection_actions.size()

	# Cycle right once: index must move by +1 mod n.
	_key(KEY_RIGHT)
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	_dump(b, "right", core)
	if b.selected_action_index != (1 % n):
		print("FAIL: right arrow, expected idx ", 1 % n)
		failures += 1

	# Cycle back left.
	_key(KEY_LEFT)
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	_dump(b, "left", core)
	if b.selected_action_index != 0:
		print("FAIL: left arrow, expected idx 0")
		failures += 1

	# Enter activates whatever is selected: a move or a stock draw.
	var moves0 = int(core.get_moves_made())
	var stock0 = int(core.stock_count())
	_key(KEY_ENTER)
	for i in range(4):
		yield(self, "idle_frame")
	_dump(b, "enter", core)
	if int(core.get_moves_made()) == moves0 and int(core.stock_count()) == stock0:
		print("FAIL: Enter did not activate the selected action")
		failures += 1

	# Gamepad: d-pad right cycles, A activates.
	n = b.selection_actions.size()
	var expect = (b.selected_action_index + 1) % n
	_joy(15)  # JOY_DPAD_RIGHT
	yield(self, "idle_frame")
	yield(self, "idle_frame")
	_dump(b, "dpad", core)
	if b.selected_action_index != expect:
		print("FAIL: d-pad right, expected idx ", expect)
		failures += 1

	moves0 = int(core.get_moves_made())
	stock0 = int(core.stock_count())
	_joy(0)   # JOY_BUTTON_0 (A)
	for i in range(4):
		yield(self, "idle_frame")
	_dump(b, "A", core)
	if int(core.get_moves_made()) == moves0 and int(core.stock_count()) == stock0:
		print("FAIL: gamepad A did not activate the selected action")
		failures += 1

	if failures == 0:
		print("PASS: keyboard and gamepad drive the TriPeaks board")
	else:
		print("FAILURES: ", failures)
	quit(failures)
