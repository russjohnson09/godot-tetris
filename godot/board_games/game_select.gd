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
## Esc/Q quits from this page; inside a game, Esc backs out to
## here (see klondike/board.gd's back navigation).

@onready var checkers_button: Button = $Center/VBox/Columns/MultiplayerColumn/CheckersButton
@onready var klondike_button: Button = $Center/VBox/Columns/SinglePlayerColumn/KlondikeButton
@onready var spider_button: Button = $Center/VBox/Columns/SinglePlayerColumn/SpiderButton
@onready var chess_button: Button = $Center/VBox/Columns/MultiplayerColumn/ChessButton
@onready var tripeaks_button: Button = $Center/VBox/Columns/SinglePlayerColumn/TriPeaksButton
@onready var golf_button: Button = $Center/VBox/Columns/SinglePlayerColumn/GolfButton
@onready var settings_button: Button = $Center/VBox/Columns/AccountColumn/SettingsButton
@onready var sign_in_temp_btn: Button = $Center/VBox/Columns/AccountColumn/SignInTempBtn
@onready var sign_in_email_btn: Button = $Center/VBox/Columns/AccountColumn/SignInEmailBtn
@onready var link_account_btn: Button = $Center/VBox/Columns/AccountColumn/LinkAccountBtn
@onready var sign_out_btn: Button = $Center/VBox/Columns/AccountColumn/SignOutBtn
@onready var signed_in_label: Label = $Center/VBox/Columns/AccountColumn/SignedInLabel
@onready var online_popup: CanvasLayer = $OnlinePopup
@onready var link_popup: CanvasLayer = $LinkPopup
@onready var sign_in_popup: CanvasLayer = $SignInPopup
@onready var settings_popup: CanvasLayer = $SettingsPopup
@onready var checkers_core: Node = $CheckersCore
@onready var firebase_auth: Node = $FirebaseAuth

const SafeArea := preload("res://scenes/safe_area.gd")
## Minimum gap between two handled back presses, in msec (guards
## platforms that deliver one back press as both a ui_cancel key
## event and a NOTIFICATION_WM_GO_BACK_REQUEST window event).
const BACK_DEBOUNCE_MSEC := 500

var last_back_msec: int = -1000000

var core: Node = null
var auth: Node = null
## Whether the signed-in line also prints the Firebase uid.
## Off by default (toggled in the Settings dialog).
var show_uid: bool = false

func _ready() -> void:
	# Android gets its own menu scene (game_select_android.tscn) so it
	# can diverge from the desktop page; identical for now.
	if OS.get_name() == "Android":
		get_tree().change_scene_to_file("res://game_select_android.tscn")
		return
	# Make the desktop window size explicit (the project viewport is
	# already 1280x800, but keep it pinned here so a future
	# phone-first viewport change can't shrink the desktop window).
	# stretch/aspect=expand scales the layout to fit.
	DisplayServer.window_set_size(Vector2i(1280, 800))
	checkers_button.pressed.connect(_on_checkers_pressed)
	klondike_button.pressed.connect(_on_klondike_pressed)
	spider_button.pressed.connect(_on_spider_pressed)
	chess_button.pressed.connect(_on_chess_pressed)
	tripeaks_button.pressed.connect(_on_tripeaks_pressed)
	golf_button.pressed.connect(_on_golf_pressed)
	settings_button.pressed.connect(_on_settings_pressed)
	sign_in_temp_btn.pressed.connect(_on_sign_in_temp_pressed)
	sign_in_email_btn.pressed.connect(_on_sign_in_email_pressed)
	link_account_btn.pressed.connect(_on_link_account_pressed)
	sign_out_btn.pressed.connect(_on_sign_out_pressed)
	core = checkers_core
	auth = firebase_auth
	if core != null and is_instance_valid(online_popup):
		# bind_core wires open_online_popup/network_game_started.
		online_popup.bind_core(core, auth)
	if is_instance_valid(settings_popup):
		settings_popup.show_uid_changed.connect(_on_show_uid_changed)
	if auth != null:
		auth.auth_changed.connect(_on_auth_changed)
		_on_auth_changed()
	get_viewport().size_changed.connect(_apply_safe_area)
	_apply_safe_area()


## Inset the centered columns by the mobile safe area so they never
## slide under the notch/gesture bar (used on iOS/landscape where
## this page still runs; Android redirects to game_select_android).
## No-op on desktop, where the insets are zero.
func _apply_safe_area() -> void:
	var insets := SafeArea.insets(self)
	var center := get_node_or_null("Center") as Control
	if center == null:
		return
	center.offset_left = insets.x
	center.offset_top = insets.y
	center.offset_right = -insets.z
	center.offset_bottom = -insets.w


func _on_checkers_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")


func _on_klondike_pressed() -> void:
	get_tree().change_scene_to_file("res://klondike/board.tscn")


func _on_spider_pressed() -> void:
	get_tree().change_scene_to_file("res://spider/board.tscn")


func _on_chess_pressed() -> void:
	get_tree().change_scene_to_file("res://chess/board.tscn")


func _on_tripeaks_pressed() -> void:
	get_tree().change_scene_to_file("res://tripeaks/board.tscn")


func _on_golf_pressed() -> void:
	get_tree().change_scene_to_file("res://golf/board.tscn")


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
		email = String(auth.get_signed_in_email())
		signing_in = bool(auth.is_signing_in())
		has_session = bool(auth.has_session())
		status = String(auth.get_status())
		if show_uid:
			uid = String(auth.get_user_id())
	if not email.is_empty():
		signed_in_label.visible = true
		signed_in_label.text = "Signed in as %s" % email
		if not uid.is_empty():
			signed_in_label.text += " (uid %s)" % uid
		sign_in_temp_btn.visible = false
		sign_in_email_btn.visible = false
		link_account_btn.visible = false
		sign_out_btn.visible = not signing_in
	elif has_session:
		# Anonymous/temp sessions carry no email but are a real
		# signed-in session (refresh token held); show the
		# Link-account upgrade path. The Firebase uid only appears
		# when the Settings dialog's uid display is enabled.
		signed_in_label.visible = true
		signed_in_label.text = ("Signed in (anonymous, uid %s)" % uid) if not uid.is_empty() else "Signed in (anonymous)"
		sign_in_temp_btn.visible = false
		sign_in_email_btn.visible = false
		link_account_btn.visible = not signing_in
		sign_out_btn.visible = not signing_in
	elif signing_in:
		signed_in_label.visible = true
		signed_in_label.text = "Signing in…"
		sign_in_temp_btn.visible = true
		sign_in_email_btn.visible = true
		link_account_btn.visible = false
		sign_out_btn.visible = false
	else:
		# Show any error from the last sign-in attempt (the status line
		# already carries its own "… failed: …" wording), if present.
		if not status.is_empty():
			signed_in_label.visible = true
			signed_in_label.text = status
		else:
			signed_in_label.visible = false
			signed_in_label.text = ""
		sign_in_temp_btn.visible = true
		sign_in_email_btn.visible = true
		link_account_btn.visible = false
		sign_out_btn.visible = false


func _unhandled_input(event: InputEvent) -> void:
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo:
		return
	match key_event.keycode:
		KEY_ESCAPE, KEY_Q:
			get_tree().quit()


## Android delivers one back press as both a ui_cancel key event
## (the popups' Esc handlers close themselves first) and a
## NOTIFICATION_WM_GO_BACK_REQUEST window event; this consumes the
## notification so it can't fall through to the OS and quit the app
## while a popup is open. The debounce makes the second delivery a
## no-op when the key event already took the step.
func _notification(what: int) -> void:
	if what != NOTIFICATION_WM_GO_BACK_REQUEST:
		return
	if _back_press_ready():
		last_back_msec = Time.get_ticks_msec()
		_handle_back()


func _back_press_ready() -> bool:
	return Time.get_ticks_msec() - last_back_msec >= BACK_DEBOUNCE_MSEC


## One step back on the root page: an open popup closes first;
## otherwise (no popup, nothing else to back out of) the app quits,
## matching Esc/Q.
func _handle_back() -> void:
	for popup in [online_popup, link_popup, sign_in_popup, settings_popup]:
		if popup != null and popup.visible:
			popup.hide_popup()
			return
	get_tree().quit()
