extends Control
## Responsive main menu example.
##
## Patterns demonstrated:
## - TopBar anchored to top (full width, fixed height)
## - BottomBar anchored to bottom (full width, fixed height)
## - Center content in ScrollContainer so it works on small/portrait screens
## - Buttons with generous minimum sizes (≥56px) for touch
## - Back button returns to the examples index

@onready var back_button: Button = $TopBar/BackButton
@onready var play_button: Button = $Center/Scroll/VBox/PlayButton
@onready var continue_button: Button = $Center/Scroll/VBox/ContinueButton
@onready var levels_button: Button = $Center/Scroll/VBox/LevelsButton
@onready var multiplayer_button: Button = $Center/Scroll/VBox/MultiplayerButton
@onready var settings_button: Button = $TopBar/SettingsIconButton


func _ready() -> void:
	back_button.pressed.connect(_on_back_pressed)
	settings_button.pressed.connect(_on_settings_pressed)
	play_button.pressed.connect(_on_play_pressed)
	continue_button.pressed.connect(_on_continue_pressed)
	levels_button.pressed.connect(_on_levels_pressed)
	multiplayer_button.pressed.connect(_on_multiplayer_pressed)
	# Grab focus for keyboard/controller navigation on desktop.
	play_button.grab_focus()


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("ui_cancel"):
		_on_back_pressed()


func _on_back_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")


func _on_settings_pressed() -> void:
	get_tree().change_scene_to_file("res://scenes/settings.tscn")


func _on_play_pressed() -> void:
	_show_toast("▶ Play pressed (demo)")


func _on_continue_pressed() -> void:
	_show_toast("Continue pressed (demo)")


func _on_levels_pressed() -> void:
	_show_toast("Level select pressed (demo)")


func _on_multiplayer_pressed() -> void:
	_show_toast("Multiplayer pressed (demo)")


func _show_toast(text: String) -> void:
	var label := Label.new()
	label.text = text
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	label.add_theme_font_size_override("font_size", 24)
	label.add_theme_color_override("font_color", Color(1, 0.9, 0.5))
	label.set_anchors_preset(Control.PRESET_CENTER_BOTTOM)
	label.position.y -= 120.0
	add_child(label)
	var tween := create_tween()
	tween.tween_property(label, "modulate:a", 0.0, 1.2).set_delay(0.8)
	tween.tween_callback(label.queue_free)
