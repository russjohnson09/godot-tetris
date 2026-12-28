extends Node

# Asset-free smoke test for the OS Info project. Instantiates
# main.tscn, checks the details label gets populated, and verifies the
# collected OS details contain the expected keys. Runs on the Godot 3.6
# binary via test.sh (xvfb-run when no display is available).

var failures = 0


func _check(cond, label):
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _ready():
	yield(get_tree(), "idle_frame")
	var main_scene = load("res://main.tscn")
	_check(main_scene != null, "main.tscn loads")
	if main_scene == null:
		get_tree().quit(1)
		return

	var main = main_scene.instance()
	get_tree().root.add_child(main)
	yield(get_tree(), "idle_frame")

	_check(main.has_node("Details"), "details label exists")
	var label_text = main.get_node("Details").text
	_check(label_text.length() > 0, "details label is populated")
	_check(main.details_text == label_text, "label matches cached details text")

	var details = main.collect_details()
	_check(details.size() >= 8, "at least 8 detail lines collected")

	var keys = []
	for entry in details:
		keys.append(entry["key"])
	_check(keys.has("OS"), "OS detail present")
	_check(keys.has("Kernel"), "Kernel detail present")
	_check(keys.has("Engine"), "Engine detail present")
	_check(keys.has("GPU"), "GPU detail present")
	_check(keys.has("CPU"), "CPU detail present")
	_check(keys.has("Screen"), "Screen detail present")
	_check(keys.has("Now"), "Now detail present")

	var os_name = OS.get_name()
	_check(not os_name.empty(), "OS.get_name() is non-empty")
	if os_name == "X11":
		_check(Input.get_mouse_mode() == Input.MOUSE_MODE_HIDDEN,
				"mouse cursor is hidden on X11 (Pi kiosk startup)")
	var os_text = main.build_details_text()
	_check(os_text.find(os_name) != -1, "OS name appears in details text")

	main.queue_free()
	yield(get_tree(), "idle_frame")
	print("smoke: %d failures" % failures)
	get_tree().quit(1 if failures > 0 else 0)