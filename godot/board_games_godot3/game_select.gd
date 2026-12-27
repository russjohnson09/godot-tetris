extends Control
## Game-select page (res://game_select.tscn): the project's main
## scene. Lists every game in the collection in three columns —
## single-player (Klondike, Spider, TriPeaks, Golf), multiplayer
## (Checkers res://main.tscn, Chess), and an account column with
## the Settings button and the sign-in controls — each launched
## as a sibling scene. More games get added here as sibling
## scenes.
##
## The columns keep the game buttons still: sign-in controls
## appear and disappear as auth state resolves, but that only
## reflows the account column, so "Choose a game" never shifts.
##
## Esc/Q/B quits from this page; inside a game, Esc backs out to
## here (see klondike/board.gd's back navigation). The buttons are
## focus-navigable with keyboard arrows or the gamepad d-pad/left
## stick (the project.godot [input] section defines ui_* defaults
## with both bindings), and ui_accept (Enter/Space/gamepad A)
## activates the focused button.

onready var checkers_button: Button = $Center/VBox/Columns/MultiplayerColumn/CheckersButton
onready var klondike_button: Button = $Center/VBox/Columns/SinglePlayerColumn/KlondikeButton
onready var spider_button: Button = $Center/VBox/Columns/SinglePlayerColumn/SpiderButton
onready var chess_button: Button = $Center/VBox/Columns/MultiplayerColumn/ChessButton
onready var tripeaks_button: Button = $Center/VBox/Columns/SinglePlayerColumn/TriPeaksButton
onready var golf_button: Button = $Center/VBox/Columns/SinglePlayerColumn/GolfButton
onready var settings_button: Button = $Center/VBox/Columns/AccountColumn/SettingsButton
onready var sign_in_temp_btn: Button = $Center/VBox/Columns/AccountColumn/SignInTempBtn
onready var sign_in_email_btn: Button = $Center/VBox/Columns/AccountColumn/SignInEmailBtn
onready var link_account_btn: Button = $Center/VBox/Columns/AccountColumn/LinkAccountBtn
onready var sign_out_btn: Button = $Center/VBox/Columns/AccountColumn/SignOutBtn
onready var signed_in_label: Label = $Center/VBox/Columns/AccountColumn/SignedInLabel
onready var online_popup: CanvasLayer = $OnlinePopup
onready var link_popup: CanvasLayer = $LinkPopup
onready var sign_in_popup: CanvasLayer = $SignInPopup
onready var settings_popup: CanvasLayer = $SettingsPopup
onready var checkers_core: Node = $CheckersCore
onready var firebase_auth: Node = $FirebaseAuth

var core: Node = null
var auth: Node = null
## Whether the signed-in line also prints the Firebase uid.
## Off by default (toggled in the Settings dialog).
var show_uid: bool = false

func _ready() -> void:
	# Android gets its own menu scene (game_select_android.tscn) so it
	# can diverge from the desktop page; identical for now.
	if OS.get_name() == "Android":
		get_tree().change_scene_to(load("res://game_select_android.tscn"))
		return
	# Make the desktop window size explicit (the project viewport is
	# already 1280x800, but keep it pinned here so a future
	# phone-first viewport change can't shrink the desktop window).
	# stretch/aspect=expand scales the layout to fit.
	OS.window_size = Vector2(1280, 800)
	# Pi kiosk startups launch this fullscreen via the pi-*
	# display scripts on an X console with no pointer attached;
	# OS.get_name() is "X11" there — hide the cursor at startup.
	# The mode is global, so it stays hidden inside the games too.
	if OS.get_name() == "X11":
		Input.set_mouse_mode(Input.MOUSE_MODE_HIDDEN)
	checkers_button.connect("pressed", self, "_on_checkers_pressed")
	klondike_button.connect("pressed", self, "_on_klondike_pressed")
	spider_button.connect("pressed", self, "_on_spider_pressed")
	chess_button.connect("pressed", self, "_on_chess_pressed")
	tripeaks_button.connect("pressed", self, "_on_tripeaks_pressed")
	golf_button.connect("pressed", self, "_on_golf_pressed")
	settings_button.connect("pressed", self, "_on_settings_pressed")
	sign_in_temp_btn.connect("pressed", self, "_on_sign_in_temp_pressed")
	sign_in_email_btn.connect("pressed", self, "_on_sign_in_email_pressed")
	link_account_btn.connect("pressed", self, "_on_link_account_pressed")
	sign_out_btn.connect("pressed", self, "_on_sign_out_pressed")
	core = checkers_core
	auth = firebase_auth
	# Initial focus so keyboard/gamepad users can navigate the menu
	# immediately (d-pad/arrows move focus, A/Enter/Space activates).
	klondike_button.grab_focus()
	if core != null and is_instance_valid(online_popup):
		# bind_core wires open_online_popup/network_game_started.
		online_popup.bind_core(core, auth)
	if is_instance_valid(settings_popup):
		settings_popup.connect("show_uid_changed", self, "_on_show_uid_changed")
	if auth != null:
		auth.connect("auth_changed", self, "_on_auth_changed")
		_on_auth_changed()


func _on_checkers_pressed() -> void:
	get_tree().change_scene_to(load("res://main.tscn"))


func _on_klondike_pressed() -> void:
	get_tree().change_scene_to(load("res://klondike/board.tscn"))


func _on_spider_pressed() -> void:
	get_tree().change_scene_to(load("res://spider/board.tscn"))


func _on_chess_pressed() -> void:
	get_tree().change_scene_to(load("res://chess/board.tscn"))


func _on_tripeaks_pressed() -> void:
	get_tree().change_scene_to(load("res://tripeaks/board.tscn"))


func _on_golf_pressed() -> void:
	get_tree().change_scene_to(load("res://golf/board.tscn"))


func _on_settings_pressed() -> void:
	if is_instance_valid(settings_popup):
		settings_popup.open(show_uid)


func _on_show_uid_changed(show: bool) -> void:
	show_uid = show
	# Re-render the signed-in line so the uid appears/disappears
	# immediately, without waiting for the next auth_changed.
	_on_auth_changed()


func _on_sign_in_temp_pressed() -> void:
	if auth != null:
		auth.sign_in_anonymously()


func _on_sign_in_email_pressed() -> void:
	# Opens the dedicated minimal sign-in/sign-up dialog (email +
	# password; sign-up happens automatically if sign-in fails).
	if is_instance_valid(sign_in_popup):
		sign_in_popup.open(auth)


func _on_link_account_pressed() -> void:
	# Anonymous sessions only (the button is hidden otherwise);
	# opens the dedicated minimal link dialog (email + password).
	if is_instance_valid(link_popup):
		link_popup.open(auth)


func _on_sign_out_pressed() -> void:
	# Same action as the popup's Sign out: drops the in-memory
	# session and deletes this device's saved refresh token.
	if auth != null:
		auth.sign_out()


func _on_auth_changed(_email: String = "", _signing_in: bool = false) -> void:
	var email := ""
	var signing_in := false
	var has_session := false
	var status := ""
	var uid := ""
	if auth != null:
		var email_val = auth.get_signed_in_email()
		email = str(email_val) if email_val != null else ""
		var signing_in_val = auth.is_signing_in()
		signing_in = signing_in_val != null and bool(signing_in_val)
		var session_val = auth.has_session()
		has_session = session_val != null and bool(session_val)
		var status_val = auth.get_status()
		status = str(status_val) if status_val != null else ""
		if show_uid:
			uid = str(auth.get_user_id())
	if not email.empty():
		signed_in_label.visible = true
		signed_in_label.text = "Signed in as %s" % email
		if not uid.empty():
			signed_in_label.text += " (uid %s)" % uid
		sign_in_temp_btn.disabled = true
		sign_in_email_btn.disabled = true
		link_account_btn.visible = false
		sign_out_btn.visible = not signing_in
	elif has_session:
		# Anonymous/temp sessions carry no email but are a real
		# signed-in session (refresh token held); show the
		# Link-account upgrade path. The Firebase uid only appears
		# when the Settings dialog's uid display is enabled.
		signed_in_label.visible = true
		signed_in_label.text = ("Signed in as anonymous (uid %s)" % uid) if not uid.empty() else "Signed in as anonymous"
		sign_in_temp_btn.disabled = true
		sign_in_email_btn.disabled = true
		link_account_btn.visible = not signing_in
		sign_out_btn.visible = not signing_in
	elif signing_in:
		signed_in_label.visible = true
		signed_in_label.text = "Signing in…"
		sign_in_temp_btn.disabled = true
		sign_in_email_btn.disabled = true
		link_account_btn.visible = false
		sign_out_btn.visible = false
	else:
		# Show any error from the last sign-in attempt (the status line
		# already carries its own "… failed: …" wording), if present.
		if not status.empty():
			signed_in_label.visible = true
			signed_in_label.text = status
		else:
			signed_in_label.visible = false
			signed_in_label.text = ""
		sign_in_temp_btn.disabled = false
		sign_in_email_btn.disabled = false
		link_account_btn.visible = false
		sign_out_btn.visible = false


func _unhandled_input(event: InputEvent) -> void:
	# ui_cancel is Esc or gamepad B (project.godot [input] defaults);
	# Q remains a keyboard-only quit. A popup that is open handles
	# ui_cancel first (and marks it handled), so this only fires when
	# no dialog is up.
	if event.is_action_pressed("ui_cancel"):
		get_tree().quit()
		return
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.scancode:
		KEY_Q:
			get_tree().quit()
