extends Control
## Start menu (scenes/start_menu.tscn): title, Light/Dark
## Human-AI toggles, the online-play entry, the signed-in line,
## local-game start, and the rules blurb -- everything the old
## Rust renderer drew as text rows, now real Godot controls that
## can be restyled in the scene. Buttons and keys do the same
## things in both cases: 1/2 toggle a side, O opens the online
## popup (via the core's open_online_popup signal), Enter starts
## a local game, and the Back button / Esc returns to the
## game-select page (main.gd's back navigation owns Esc).

@export var signed_in_color: Color = Color(1.0, 0.784, 0.157)
@export var signing_in_color: Color = Color(0.941, 0.863, 0.706)
@export var idle_color: Color = Color(0.941, 0.863, 0.706)

const SafeArea := preload("res://scenes/safe_area.gd")
## Touch UI (Android/iOS): button fonts scale by TOUCH_FONT_SCALE and
## buttons grow to TOUCH_TAP_MIN px tall — smaller than the HUD's
## 120px targets because this menu stacks five buttons plus several
## text rows, and a 120px-tall row would push the stack off a phone
## screen. The 72px floor is still comfortably finger-sized.
const TOUCH_FONT_SCALE := 1.6
const TOUCH_TAP_MIN := 72.0

var core: Node = null
## The shared FirebaseAuth extension node (firebase_auth_godot):
## owns sign-in state; the signed-in line reads it, not the core.
var auth: Node = null

@onready var light_button: Button = $Center/VBox/LightButton
@onready var dark_button: Button = $Center/VBox/DarkButton
@onready var online_button: Button = $Center/VBox/OnlineButton
@onready var signed_in_label: Label = $Center/VBox/SignedInLabel
@onready var start_button: Button = $Center/VBox/StartButton
@onready var back_button: Button = $Center/VBox/BackButton


func _ready() -> void:
	light_button.pressed.connect(_on_light_pressed)
	dark_button.pressed.connect(_on_dark_pressed)
	online_button.pressed.connect(_on_online_pressed)
	start_button.pressed.connect(_on_start_pressed)
	back_button.pressed.connect(_on_back_pressed)
	if SafeArea.is_touch_ui():
		_apply_touch_ui()


## Grow the menu buttons for finger-sized taps (see the TOUCH_*
## constants for why the scale is below the HUD's). Idempotent;
## _ready() calls it once on touch devices.
func _apply_touch_ui() -> void:
	for button in [light_button, dark_button, online_button, start_button, back_button]:
		var font_size: int = button.get_theme_font_size("font_size")
		if font_size > 0:
			button.add_theme_font_size_override(
				"font_size", roundi(font_size * TOUCH_FONT_SCALE)
			)
		button.custom_minimum_size.y = maxf(button.custom_minimum_size.y, TOUCH_TAP_MIN)


func bind_core(new_core: Node, auth_node: Node = null) -> void:
	core = new_core
	auth = auth_node
	core.state_changed.connect(_on_state_changed)
	if auth != null:
		auth.auth_changed.connect(_on_auth_changed)
	refresh()


func _on_state_changed(_state: String) -> void:
	refresh()


func _on_auth_changed(_email: String, _signing_in: bool) -> void:
	_refresh_signed_in()


func refresh() -> void:
	if core == null:
		return
	_refresh_player_buttons()
	_refresh_signed_in()


func _refresh_player_buttons() -> void:
	light_button.text = "Light (bottom): %s  [1]" % String(core.get_light_type()).capitalize()
	dark_button.text = "Dark (top): %s  [2]" % String(core.get_dark_type()).capitalize()


func _refresh_signed_in() -> void:
	if core == null or auth == null:
		online_button.visible = false
		return
	# Online play requires a Firebase session, which is created on
	# the board-games menu (this page has no sign-in UI); the
	# button only appears once one exists.
	online_button.visible = bool(auth.has_session())
	var email := String(auth.get_signed_in_email())
	if not email.is_empty():
		_set_signed_in_text("Signed in as %s — online play unlocked" % email, signed_in_color)
	elif bool(auth.has_session()):
		# Anonymous/temp sessions carry no email but are a real
		# signed-in session (refresh token held).
		_set_signed_in_text("Signed in (anonymous) — online play unlocked", signed_in_color)
	elif bool(auth.is_signing_in()):
		_set_signed_in_text("Signing in…", signing_in_color)
	else:
		_set_signed_in_text("Not signed in — online play needs a sign-in", idle_color)


func _set_signed_in_text(text: String, color: Color) -> void:
	signed_in_label.text = text
	signed_in_label.add_theme_color_override("font_color", color)


func _on_light_pressed() -> void:
	core.toggle_light_player()
	refresh()


func _on_dark_pressed() -> void:
	core.toggle_dark_player()
	refresh()


func _on_online_pressed() -> void:
	core.request_open_online_popup()


func _on_start_pressed() -> void:
	core.start_local_game()


func _on_back_pressed() -> void:
	get_tree().change_scene_to_file("res://game_select.tscn")


func _unhandled_input(event: InputEvent) -> void:
	if core == null or not visible:
		return
	# The start menu stays visible under the online popup; without
	# this its shortcuts still fire behind the popup (Enter would
	# start a local game while it is open).
	if bool(core.is_popup_open()):
		return
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.keycode:
		KEY_1:
			_on_light_pressed()
		KEY_2:
			_on_dark_pressed()
		KEY_O:
			if online_button.visible:
				_on_online_pressed()
		KEY_ENTER, KEY_KP_ENTER:
			_on_start_pressed()
		KEY_ESCAPE, KEY_Q:
			get_tree().quit()
