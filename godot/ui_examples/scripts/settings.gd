extends Control
## Touch-friendly settings screen example.
##
## Patterns demonstrated:
## - ScrollContainer so the page works on short/portrait screens
## - Sliders with large grab height (48px) for touch dragging
## - CheckBoxes with 56px minimum size
## - Segmented button row (Low/Medium/High) that shares width equally
## - Live value labels next to sliders

@onready var back_button: Button = $TopBar/BackButton
@onready var music_slider: HSlider = $Scroll/VBox/Margin/Inner/MusicRow/MusicSlider
@onready var music_value: Label = $Scroll/VBox/Margin/Inner/MusicRow/MusicValue
@onready var sfx_slider: HSlider = $Scroll/VBox/Margin/Inner/SfxRow/SfxSlider
@onready var sfx_value: Label = $Scroll/VBox/Margin/Inner/SfxRow/SfxValue
@onready var mute_toggle: CheckBox = $Scroll/VBox/Margin/Inner/MuteRow/MuteToggle
@onready var fullscreen_toggle: CheckBox = $Scroll/VBox/Margin/Inner/FullscreenRow/FullscreenToggle
@onready var quality_low: Button = $Scroll/VBox/Margin/Inner/QualityBox/QualityLow
@onready var quality_med: Button = $Scroll/VBox/Margin/Inner/QualityBox/QualityMed
@onready var quality_high: Button = $Scroll/VBox/Margin/Inner/QualityBox/QualityHigh
@onready var status_label: Label = $Scroll/VBox/Margin/Inner/StatusLabel

var _quality: String = "Medium"


func _ready() -> void:
	back_button.pressed.connect(_on_back_pressed)
	music_slider.value_changed.connect(_on_music_changed)
	sfx_slider.value_changed.connect(_on_sfx_changed)
	mute_toggle.toggled.connect(_on_mute_toggled)
	fullscreen_toggle.toggled.connect(_on_fullscreen_toggled)
	quality_low.pressed.connect(_set_quality.bind("Low"))
	quality_med.pressed.connect(_set_quality.bind("Medium"))
	quality_high.pressed.connect(_set_quality.bind("High"))
	_on_music_changed(music_slider.value)
	_on_sfx_changed(sfx_slider.value)
	_set_quality(_quality)
	fullscreen_toggle.button_pressed = DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("ui_cancel"):
		_on_back_pressed()
		return
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_F:
			fullscreen_toggle.button_pressed = not fullscreen_toggle.button_pressed


func _on_back_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")


func _on_music_changed(value: float) -> void:
	music_value.text = "%d%%" % roundi(value * 100.0)
	_update_status("Music %s" % music_value.text)


func _on_sfx_changed(value: float) -> void:
	sfx_value.text = "%d%%" % roundi(value * 100.0)
	_update_status("Effects %s" % sfx_value.text)


func _on_mute_toggled(on: bool) -> void:
	music_slider.editable = not on
	sfx_slider.editable = not on
	_update_status("Mute %s" % ("on" if on else "off"))


func _on_fullscreen_toggled(on: bool) -> void:
	if on:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN)
	else:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	_update_status("Fullscreen %s" % ("on" if on else "off"))


func _set_quality(quality: String) -> void:
	_quality = quality
	for button in [quality_low, quality_med, quality_high]:
		button.modulate = Color(1, 1, 1) if button.text == quality else Color(0.75, 0.75, 0.8)
	_update_status("Quality: %s" % quality)


func _update_status(text: String) -> void:
	status_label.text = text
