extends Node

# Dev tool: instances the launcher, exercises navigation, and writes
# PNGs under screenshots/ (gitignored). Needs a real renderer:
#   xvfb-run -a "$GODOT3" --path . tools/capture_screenshots.tscn \
#     --video-driver GLES2 --audio-driver Dummy

var main = null


func _ready():
	Directory.new().make_dir_recursive("res://screenshots")
	yield(get_tree(), "idle_frame")
	main = load("res://main.tscn").instance()
	get_tree().root.add_child(main)
	yield(get_tree(), "idle_frame")
	yield(get_tree(), "idle_frame")
	yield(get_tree().create_timer(0.4), "timeout")
	_capture("res://screenshots/launcher_games.png")
	_press(KEY_RIGHT)
	yield(get_tree().create_timer(0.5), "timeout")
	_capture("res://screenshots/launcher_retroarch.png")
	for _i in range(3):
		_press(KEY_DOWN)
	yield(get_tree().create_timer(0.5), "timeout")
	_capture("res://screenshots/launcher_scrolled.png")
	_press(KEY_ENTER)
	yield(get_tree().create_timer(0.4), "timeout")
	_capture("res://screenshots/launcher_overlay.png")
	get_tree().quit(0)


func _press(scancode):
	var event = InputEventKey.new()
	event.pressed = true
	event.scancode = scancode
	main._input(event)


func _capture(path):
	var img = get_viewport().get_texture().get_data()
	img.flip_y()
	img.save_png(path)
	print("saved ", path)
