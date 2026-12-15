extends Control
## Main menu for UI examples.
##
## Demonstrates:
## - Full-rect anchors so the UI fills any window size
## - CenterContainer + ScrollContainer for small screens
## - Minimum touch target sizes (64px tall buttons)
## - Keyboard shortcuts alongside touch/mouse

@onready var menu_button: Button = $Center/ScrollContainer/VBox/MenuButton
@onready var settings_button: Button = $Center/ScrollContainer/VBox/SettingsButton
@onready var hud_button: Button = $Center/ScrollContainer/VBox/HudButton
@onready var form_button: Button = $Center/ScrollContainer/VBox/FormButton
@onready var dialog_button: Button = $Center/ScrollContainer/VBox/DialogButton


func _ready() -> void:
	menu_button.pressed.connect(_on_menu_button_pressed)
	settings_button.pressed.connect(_on_settings_button_pressed)
	hud_button.pressed.connect(_on_hud_button_pressed)
	form_button.pressed.connect(_on_form_button_pressed)
	dialog_button.pressed.connect(_on_dialog_button_pressed)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("ui_cancel"):
		get_tree().quit()
		return
	if event is InputEventKey and event.pressed and not event.echo:
		match event.keycode:
			KEY_1:
				_on_menu_button_pressed()
			KEY_2:
				_on_settings_button_pressed()
			KEY_3:
				_on_hud_button_pressed()
			KEY_4:
				_on_form_button_pressed()
			KEY_5:
				_on_dialog_button_pressed()


func _on_menu_button_pressed() -> void:
	get_tree().change_scene_to_file("res://scenes/main_menu.tscn")


func _on_settings_button_pressed() -> void:
	get_tree().change_scene_to_file("res://scenes/settings.tscn")


func _on_hud_button_pressed() -> void:
	get_tree().change_scene_to_file("res://scenes/hud_demo.tscn")


func _on_form_button_pressed() -> void:
	get_tree().change_scene_to_file("res://scenes/form_demo.tscn")


func _on_dialog_button_pressed() -> void:
	get_tree().change_scene_to_file("res://scenes/dialog_demo.tscn")
