extends Control
## BPM tapper: one big TAP button, one readout.
##
## Press the button in time with the music. The BPM shown is the
## number of taps in the last 5 seconds multiplied by 12 (see
## beat_tracker.gd, which owns the counting). The readout refreshes
## every frame, so when the tapping stops the taps age out of the
## 5-second window one by one and the BPM decays back to 0 instead
## of freezing on the last reading.
##
## Space registers a tap too, for desktop/keyboard use. The button
## is set to FOCUS_NONE so a focused button cannot also fire on
## Space and double-count a single keypress.

@onready var bpm_label: Label = $Margin/VBox/BpmLabel
@onready var count_label: Label = $Margin/VBox/CountLabel
@onready var tap_button: Button = $Margin/VBox/TapButton
@onready var tap_sound: AudioStreamPlayer = $TapSound

var _tracker := BeatTracker.new()
var _shown_bpm := -1
var _shown_count := -1


func _ready() -> void:
	tap_button.pressed.connect(register_tap)
	_refresh_label()


func _process(_delta: float) -> void:
	_refresh_label()


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_SPACE:
			register_tap()
			get_viewport().set_input_as_handled()


## Record one beat at the current time and refresh the readout.
## Public (not just the button callback) so headless tests can tap
## the scene without simulating real button presses.
func register_tap() -> void:
	_tracker.tap(_now())
	tap_sound.play()
	_refresh_label()


func _now() -> float:
	return Time.get_ticks_msec() / 1000.0


func _refresh_label() -> void:
	var now := _now()
	var bpm := _tracker.bpm(now)
	var count := _tracker.tap_count(now)
	if bpm == _shown_bpm and count == _shown_count:
		return
	_shown_bpm = bpm
	_shown_count = count
	bpm_label.text = str(bpm)
	count_label.text = "%d taps in last 5s × %d" % [count, BeatTracker.BPM_MULTIPLIER]
