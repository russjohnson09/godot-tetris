extends Control
## Android variant of the game-select page (res://game_select_android.tscn).
## Differs from game_select.gd only in which Klondike scene the
## Klondike button launches (board_android.tscn) so the Android
## board can diverge (touch layout, branding, etc.) without
## touching the desktop page.
##
## Esc/Q quits, game buttons launch their scenes.

@onready var checkers_button: Button = $Center/VBox/CheckersButton
@onready var klondike_button: Button = $Center/VBox/KlondikeButton


func _ready() -> void:
	checkers_button.pressed.connect(_on_checkers_pressed)
	klondike_button.pressed.connect(_on_klondike_pressed)


func _on_checkers_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")


func _on_klondike_pressed() -> void:
	get_tree().change_scene_to_file("res://klondike/board_android.tscn")


func _unhandled_input(event: InputEvent) -> void:
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.keycode:
		KEY_ESCAPE, KEY_Q:
			get_tree().quit()
