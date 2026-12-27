extends Node

var failures = 0


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _key(scancode):
	var event = InputEventKey.new()
	event.pressed = true
	event.echo = false
	event.scancode = scancode
	return event


func _action(name):
	var event = InputEventAction.new()
	event.action = name
	event.pressed = true
	return event


func _joypad(button_index):
	var event = InputEventJoypadButton.new()
	event.button_index = button_index
	event.pressed = true
	return event


func _ready():
	yield(get_tree(), "idle_frame")
	var packed = load("res://main.tscn")
	_check(packed != null, "main.tscn loads")
	if packed == null:
		get_tree().quit(1)
		return

	var main = packed.instance()
	get_tree().root.add_child(main)
	yield(get_tree(), "idle_frame")
	yield(get_tree(), "idle_frame")

	_check(main.categories.size() == 5, "five mock categories present")
	var all_have_items = true
	for category in main.categories:
		if category.get("items", []).empty():
			all_have_items = false
	_check(all_have_items, "every category has mock items")
	_check(main.category_nodes.size() == main.categories.size(), "one tab node per category")
	_check(main.column_nodes.size() == main.categories.size(), "one item column per category")
	var first_rows = main.column_nodes[0].get_node("Items").get_child_count()
	_check(first_rows == main.categories[0]["items"].size(), "first column lists every item")
	_check(Input.get_mouse_mode() == Input.MOUSE_MODE_HIDDEN, "mouse cursor is hidden")
	_check(str(main.clock_label.text).length() > 4, "clock label is populated")
	_check(str(main.breadcrumb_label.text).find("/") >= 0, "breadcrumb shows category path")

	var games = main.categories[0]
	main._input(_key(KEY_DOWN))
	_check(main.item_indices[0] == 1, "down arrow selects next item")
	main._input(_key(KEY_DOWN))
	_check(main.item_indices[0] == 2, "down arrow advances again")
	main._input(_key(KEY_UP))
	_check(main.item_indices[0] == 1, "up arrow reverses item selection")
	for step in range(20):
		main._input(_key(KEY_DOWN))
	_check(main.item_indices[0] == games["items"].size() - 1, "item selection clamps at last row")

	main._input(_key(KEY_RIGHT))
	_check(main.category_index == 1, "right arrow moves to next category")
	_check(main.item_indices[1] == 0, "new category starts at its remembered row")
	main._input(_key(KEY_LEFT))
	_check(main.category_index == 0, "left arrow returns to first category")
	_check(main.item_indices[0] == games["items"].size() - 1, "item selection is remembered per category")
	for step in range(10):
		main._input(_key(KEY_LEFT))
	_check(main.category_index == 0, "category selection clamps at first tab")
	for step in range(10):
		main._input(_key(KEY_RIGHT))
	_check(main.category_index == main.categories.size() - 1, "category selection clamps at last tab")

	main._input(_action("ui_left"))
	_check(main.category_index == main.categories.size() - 2, "ui_left action navigates categories")
	main._input(_joypad(JOY_DPAD_DOWN))
	_check(main.item_indices[main.category_index] == 1, "d-pad down button selects next item")
	main._input(_joypad(JOY_DPAD_UP))
	_check(main.item_indices[main.category_index] == 0, "d-pad up button selects previous item")

	var settings = main.categories[main.category_index]
	var expected = str(settings["items"][0]["title"])
	main._input(_action("ui_accept"))
	_check(main.overlay_open, "accept opens the launch overlay")
	_check(main.overlay_title.text == expected, "overlay shows the selected item title")
	_check(main.launched_title == expected, "launch records the item title")
	_check(main.overlay.visible, "overlay node is visible after launch")
	main._input(_action("ui_cancel"))
	_check(not main.overlay_open, "cancel dismisses the launch overlay")
	_check(not main.overlay.visible, "overlay node hides after dismiss")

	main.queue_free()
	yield(get_tree(), "idle_frame")
	if failures == 0:
		print("ok - all launcher godot3 checks passed")
		get_tree().quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		get_tree().quit(1)
