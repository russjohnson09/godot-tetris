extends CanvasLayer
## Minimal "sign in / sign up" dialog
## (scenes/sign_in_popup.tscn): just email + password, shown from
## the game-select menu's Sign in button. It tries
## `FirebaseAuth.sign_in` first; when that request fails (unknown
## email or wrong password alike — Firebase returns
## INVALID_LOGIN_CREDENTIALS for both), it falls back once to
## `sign_up`, so new users get an account without choosing a
## mode. All styling/layout lives in the .tscn; this script only
## wires the controls and polls the auth node's status while
## open, like link_account_popup.gd does.

var auth: Node = null
## True while the automatic sign-up fallback has already run for
## the current submit — prevents an infinite sign-in→sign-up
## loop when both fail (e.g. wrong password on an existing
## account: sign-up then fails EMAIL_EXISTS and we stop).
var fell_back: bool = false
var was_busy: bool = false
## True only between our own submit and the request's completion
## — keeps unrelated background refreshes from triggering the
## sign-up fallback or closing the dialog.
var attempted: bool = false

onready var email_edit: LineEdit = $Center/Panel/Margin/VBox/EmailEdit
onready var password_edit: LineEdit = $Center/Panel/Margin/VBox/PasswordEdit
onready var submit_button: Button = $Center/Panel/Margin/VBox/SubmitButton
onready var status_label: Label = $Center/Panel/Margin/VBox/StatusLabel
onready var close_button: Button = $Center/Panel/Margin/VBox/HeaderRow/CloseButton


func _ready() -> void:
	close_button.connect("pressed", self, "hide_popup")
	submit_button.connect("pressed", self, "_on_submit_pressed")
	email_edit.connect("text_entered", self, "_on_email_submitted")
	password_edit.connect("text_entered", self, "_on_submit_pressed")
	visible = false


## Show the dialog bound to the scene's FirebaseAuth node. The
## email field keeps whatever was typed before (retries); the
## password is always cleared.
func open(auth_node: Node) -> void:
	auth = auth_node
	fell_back = false
	was_busy = false
	attempted = false
	password_edit.text = ""
	status_label.text = ""
	visible = true
	email_edit.grab_focus()


func hide_popup() -> void:
	visible = false
	# Never leave a typed password behind in the field.
	password_edit.text = ""


## text_entered handler: the email field's Enter moves focus to the
## password field (the old inline lambda).
func _on_email_submitted(_text: String) -> void:
	password_edit.grab_focus()


func _unhandled_input(event: InputEvent) -> void:
	if not visible or not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if key_event.pressed and not key_event.echo and key_event.scancode == KEY_ESCAPE:
		hide_popup()
		get_viewport().set_input_as_handled()


func _process(_delta: float) -> void:
	if not visible or auth == null:
		return
	var busy: bool = bool(auth.is_busy())
	submit_button.disabled = busy
	submit_button.text = "Signing up…" if (busy and fell_back) else ("Signing in…" if busy else "Sign in")
	status_label.text = str(auth.get_status())
	# The busy→idle edge is where a request's outcome lands:
	# success gives the session an email (close the dialog); a
	# failed sign-in falls through to one automatic sign-up.
	if was_busy and not busy and attempted:
		_on_auth_idle()
	was_busy = busy


## Called once per completed auth request while the dialog is
## open. A session with an email means sign-in (or the sign-up
## fallback) succeeded; anything else means the request failed.
func _on_auth_idle() -> void:
	var signed_email = auth.get_signed_in_email()
	if signed_email != null and not str(signed_email).empty():
		attempted = false
		hide_popup()
		return
	if not fell_back:
		fell_back = true
		# The dialog has a single password field, so it is passed
		# as its own confirmation (same trick as link_account).
		# `attempted` stays true so this fallback's own
		# busy→idle edge is handled too (success closes, failure
		# stops because fell_back is set).
		auth.sign_up(email_edit.text, password_edit.text, password_edit.text)
	else:
		# Both attempts failed — the auth node's status line
		# (shown above) carries the error; the user can edit the
		# fields and submit again, which resets `fell_back` via a
		# fresh sign-in attempt.
		attempted = false


func _on_submit_pressed() -> void:
	if auth == null or bool(auth.is_busy()):
		return
	fell_back = false
	was_busy = false
	attempted = true
	auth.sign_in(email_edit.text, password_edit.text)
