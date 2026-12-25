extends Control
## Game-select page (res://game_select.tscn): the project's main
## scene. Lists every game in the collection — Checkers
## (res://main.tscn), Klondike, Spider, Chess, TriPeaks and Golf —
## each launched as a sibling scene. More games get added here as
## sibling scenes.
##
## Esc/Q quits from this page; inside a game, Esc backs out to
## here (see klondike/board.gd's back navigation).

@onready var checkers_button: Button = $Center/VBox/CheckersButton
@onready var klondike_button: Button = $Center/VBox/KlondikeButton
@onready var spider_button: Button = $Center/VBox/SpiderButton
@onready var chess_button: Button = $Center/VBox/ChessButton
@onready var tripeaks_button: Button = $Center/VBox/TriPeaksButton
@onready var golf_button: Button = $Center/VBox/GolfButton
@onready var sign_in_temp_btn: Button = $Center/VBox/SignInTempBtn
@onready var sign_in_email_btn: Button = $Center/VBox/SignInEmailBtn
@onready var link_account_btn: Button = $Center/VBox/LinkAccountBtn
@onready var sign_out_btn: Button = $Center/VBox/SignOutBtn
@onready var signed_in_label: Label = $Center/VBox/SignedInLabel
@onready var online_popup: CanvasLayer = $OnlinePopup
@onready var link_popup: CanvasLayer = $LinkPopup
@onready var sign_in_popup: CanvasLayer = $SignInPopup
@onready var checkers_core: Node = $CheckersCore
@onready var firebase_auth: Node = $FirebaseAuth

var core: Node = null
var auth: Node = null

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
	sign_in_temp_btn.pressed.connect(_on_sign_in_temp_pressed)
	sign_in_email_btn.pressed.connect(_on_sign_in_email_pressed)
	link_account_btn.pressed.connect(_on_link_account_pressed)
	sign_out_btn.pressed.connect(_on_sign_out_pressed)
	core = checkers_core
	auth = firebase_auth
	if core != null and is_instance_valid(online_popup):
		# bind_core wires open_online_popup/network_game_started.
		online_popup.bind_core(core, auth)
	if auth != null:
		auth.auth_changed.connect(_on_auth_changed)
		_on_auth_changed()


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
	if auth != null:
		email = String(auth.get_signed_in_email())
		signing_in = bool(auth.is_signing_in())
		has_session = bool(auth.has_session())
		status = String(auth.get_status())
	if not email.is_empty():
		signed_in_label.visible = true
		signed_in_label.text = "Signed in as %s" % email
		sign_in_temp_btn.visible = false
		sign_in_email_btn.visible = false
		link_account_btn.visible = false
		sign_out_btn.visible = not signing_in
	elif has_session:
		# Anonymous/temp sessions carry no email but are a real
		# signed-in session (refresh token held); show the Firebase
		# uid once the session refresh has delivered it, plus the
		# Link-account upgrade path.
		var uid := String(auth.get_user_id()) if auth != null else ""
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
