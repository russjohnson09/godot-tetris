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
@onready var spider_button: Button = $Center/VBox/SpiderButton
@onready var sign_in_temp_btn: Button = $Center/VBox/SignInTempBtn
@onready var sign_in_email_btn: Button = $Center/VBox/SignInEmailBtn
@onready var online_popup: CanvasLayer = $OnlinePopup
@onready var checkers_core: Node = $CheckersCore

var core: Node = null


func _ready() -> void:
	checkers_button.pressed.connect(_on_checkers_pressed)
	klondike_button.pressed.connect(_on_klondike_pressed)
	spider_button.pressed.connect(_on_spider_pressed)
	sign_in_temp_btn.pressed.connect(_on_sign_in_temp_pressed)
	sign_in_email_btn.pressed.connect(_on_sign_in_email_pressed)
	core = checkers_core
	if core != null and is_instance_valid(online_popup):
		online_popup.bind_core(core)
		core.open_online_popup.connect(online_popup.show_popup)
		core.network_game_started.connect(online_popup.hide_popup)
		core.auth_changed.connect(_on_auth_changed)


func _on_checkers_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")


func _on_klondike_pressed() -> void:
	get_tree().change_scene_to_file("res://klondike/board_android.tscn")


func _on_spider_pressed() -> void:
	get_tree().change_scene_to_file("res://spider/board.tscn")


func _on_sign_in_temp_pressed() -> void:
	if core != null:
		core.start_anonymous_auth()


func _on_sign_in_email_pressed() -> void:
	if is_instance_valid(online_popup):
		online_popup.show_popup()


func _on_auth_changed() -> void:
	var email := ""
	if core != null:
		email = String(core.get_signed_in_email())
	if email.is_empty():
		sign_in_temp_btn.visible = true
		sign_in_email_btn.visible = true
	else:
		sign_in_temp_btn.visible = false
		sign_in_email_btn.visible = false


func _unhandled_input(event: InputEvent) -> void:
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.keycode:
		KEY_ESCAPE, KEY_Q:
			get_tree().quit()
