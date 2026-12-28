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

export var signed_in_color: Color = Color(1.0, 0.784, 0.157)
export var signing_in_color: Color = Color(0.941, 0.863, 0.706)
export var idle_color: Color = Color(0.941, 0.863, 0.706)

var core: Node = null
## The shared FirebaseAuth extension node (the `firebase_auth` module in godot/board_games_godot3/rust):
## owns sign-in state; the signed-in line reads it, not the core.
var auth: Node = null

onready var light_button: Button = $Center/VBox/LightButton
onready var dark_button: Button = $Center/VBox/DarkButton
onready var online_button: Button = $Center/VBox/OnlineButton
onready var signed_in_label: Label = $Center/VBox/SignedInLabel
onready var start_button: Button = $Center/VBox/StartButton
onready var back_button: Button = $Center/VBox/BackButton


func _ready() -> void:
	light_button.connect("pressed", self, "_on_light_pressed")
	dark_button.connect("pressed", self, "_on_dark_pressed")
	online_button.connect("pressed", self, "_on_online_pressed")
	start_button.connect("pressed", self, "_on_start_pressed")
	back_button.connect("pressed", self, "_on_back_pressed")


func bind_core(new_core: Node, auth_node: Node = null) -> void:
	core = new_core
	auth = auth_node
	# Deferred: state_changed fires from inside a Rust core call, and
	# refresh() re-enters the core (gdnative 0.11 rejects re-entrant
	# borrows), which would show null player types.
	core.connect("state_changed", self, "_on_state_changed_deferred")
	if auth != null:
		auth.connect("auth_changed", self, "_on_auth_changed")
	refresh()


func _on_state_changed_deferred(_state: String) -> void:
	call_deferred("refresh")


func _on_auth_changed(_email: String, _signing_in: bool) -> void:
	_refresh_signed_in()


func refresh() -> void:
	if core == null:
		return
	_refresh_player_buttons()
	_refresh_signed_in()


func _refresh_player_buttons() -> void:
	var light_val = core.get_light_type()
	var dark_val = core.get_dark_type()
	light_button.text = "Light (bottom): %s  [1]" % (str(light_val).capitalize() if light_val != null else "")
	dark_button.text = "Dark (top): %s  [2]" % (str(dark_val).capitalize() if dark_val != null else "")


func _refresh_signed_in() -> void:
	if core == null or auth == null:
		online_button.visible = false
		return
	# Online play requires a Firebase session, which is created on
	# the board-games menu (this page has no sign-in UI); the
	# button only appears once one exists.
	online_button.visible = _auth_bool(auth.has_session())
	var email_val = auth.get_signed_in_email()
	var email := str(email_val) if email_val != null else ""
	if not email.empty():
		_set_signed_in_text("Signed in as %s — online play unlocked" % email, signed_in_color)
	elif _auth_bool(auth.has_session()):
		# Anonymous/temp sessions carry no email but are a real
		# signed-in session (refresh token held).
		_set_signed_in_text("Signed in as anonymous — online play unlocked", signed_in_color)
	elif _auth_bool(auth.is_signing_in()):
		_set_signed_in_text("Signing in…", signing_in_color)
	else:
		_set_signed_in_text("Not signed in — online play needs a sign-in", idle_color)


## bool() fails on null in Godot 3; the auth node's GDNative script may
## not be attached when bind_core runs during the parent's _ready, so
## treat an unanswered query as false instead of erroring.
func _auth_bool(value) -> bool:
	return value != null and bool(value)


func _set_signed_in_text(text: String, color: Color) -> void:
	signed_in_label.text = text
	signed_in_label.add_color_override("font_color", color)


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
	get_tree().change_scene_to(load("res://game_select.tscn"))


func _unhandled_input(event: InputEvent) -> void:
	if core == null or not visible:
		return
	# The start menu stays visible under the online popup; without
	# this its shortcuts still fire behind the popup (Enter would
	# start a local game while it is open).
	if _core_bool(core.is_popup_open()):
		return
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.scancode:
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

## bool() fails on null in Godot 3; a bound core's GDNative script may
## not be attached when refresh runs during the parent's _ready, so
## treat an unanswered query as false instead of erroring.
func _core_bool(value) -> bool:
	return value != null and bool(value)
