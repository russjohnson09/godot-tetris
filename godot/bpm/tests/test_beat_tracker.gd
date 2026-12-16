extends SceneTree
## Headless checks for the BPM tapper. Run (after a one-time import
## so the `BeatTracker` global class is registered):
##
##   godot-4 --headless --path godot/bpm --import
##   godot-4 --headless --path godot/bpm -s res://tests/test_beat_tracker.gd
##
## Exits 0 when every check passes, 1 otherwise.

var _failures := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	_check_tracker()
	await _check_main_scene()
	if _failures == 0:
		print("PASS: all BPM tapper checks passed")
		quit(0)
	else:
		push_error("FAIL: %d BPM tapper check(s) failed" % _failures)
		quit(1)


func _expect(condition: bool, message: String) -> void:
	if condition:
		print("ok - ", message)
	else:
		_failures += 1
		push_error("FAIL - " + message)


func _check_tracker() -> void:
	var tracker := BeatTracker.new()
	_expect(tracker.bpm(0.0) == 0, "no taps -> 0 BPM")
	tracker.tap(0.0)
	_expect(tracker.bpm(0.0) == 12, "1 tap -> 12 BPM (1 x 12)")
	for i in range(1, 10):
		tracker.tap(float(i) * 0.5) # taps at 0.5s .. 4.5s, 10 total
	_expect(tracker.tap_count(4.5) == 10, "10 taps inside the window at t=4.5")
	_expect(tracker.bpm(4.5) == 120, "10 taps in 5s -> 120 BPM (10 x 12)")
	_expect(tracker.bpm(5.0) == 108, "tap at t=0 expires on the 5s boundary -> 9 x 12")
	_expect(tracker.bpm(10.0) == 0, "all taps aged out by t=10 -> 0 BPM")
	tracker.reset()
	_expect(tracker.bpm(10.0) == 0, "reset() clears the count")


func _check_main_scene() -> void:
	var packed: PackedScene = load("res://main.tscn")
	_expect(packed != null, "main.tscn loads")
	if packed == null:
		return
	var main = packed.instantiate()
	root.add_child(main)
	await process_frame # let _ready() wire up the @onready nodes
	var bpm_label: Label = main.get_node("Margin/VBox/BpmLabel")
	var count_label: Label = main.get_node("Margin/VBox/CountLabel")
	var tap_button: Button = main.get_node("Margin/VBox/TapButton")
	_expect(bpm_label.text == "0", "readout starts at 0 BPM")
	for i in 10:
		main.register_tap()
	_expect(bpm_label.text == "120", "10 rapid taps -> 120 on the readout")
	_expect(count_label.text == "10 taps in last 5s × 12", "count line shows taps x 12")
	var space := InputEventKey.new()
	space.keycode = KEY_SPACE
	space.pressed = true
	main._unhandled_input(space)
	_expect(bpm_label.text == "132", "Space registers a tap too (11 x 12)")
	_expect(tap_button.text == "TAP", "the single tap button is labelled TAP")
	main.queue_free()
	await process_frame
