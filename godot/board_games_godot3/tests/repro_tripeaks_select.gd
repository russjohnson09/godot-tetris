extends SceneTree
## Repro: navigate menu to TriPeaks with synthetic input, press A/Enter,
## verify the board scene loads and the app doesn't bounce back/quit.

func _push_joypad(button_index: int) -> void:
	var press := InputEventJoypadButton.new()
	press.button_index = button_index
	press.pressed = true
	Input.parse_input_event(press)
	var release := InputEventJoypadButton.new()
	release.button_index = button_index
	release.pressed = false
	Input.parse_input_event(release)


func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var packed: PackedScene = load("res://game_select.tscn")
	var page: Control = packed.instance()
	root.add_child(page)
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	# Klondike -> Spider -> TriPeaks (d-pad down x2), then A (joy 0).
	_push_joypad(13)
	yield(self, "idle_frame")
	_push_joypad(13)
	yield(self, "idle_frame")
	var focused: Control = page.get_focus_owner()
	print("focused before A: ", focused.name if focused != null else "<none>")
	_push_joypad(0)

	for i in range(12):
		yield(self, "idle_frame")
		var scene = current_scene
		var name = scene.name if scene != null else "<null>"
		print("frame %d: current_scene=%s" % [i, name])
	quit(0)
