extends CanvasLayer
## Minimal "link account" dialog (scenes/link_account_popup.tscn):
## just email + password, shown from the game-select menu's
## Link account button for anonymous Firebase sessions. It calls
## the shared FirebaseAuth node's `link_account` func, which
## upgrades the anonymous account in place (same uid). All
## styling/layout lives in the .tscn; this script only wires the
## controls and polls the auth node's status while open, like
## online_popup.gd does.

var auth: Node = null
## Set when the user submits the form, so the popup knows a
## successful link (email appears on the session) should close it.
var link_attempted: bool = false

onready var email_edit: LineEdit = $Center/Panel/Margin/VBox/EmailEdit
onready var password_edit: LineEdit = $Center/Panel/Margin/VBox/PasswordEdit
onready var link_button: Button = $Center/Panel/Margin/VBox/LinkButton
onready var status_label: Label = $Center/Panel/Margin/VBox/StatusLabel
onready var close_button: Button = $Center/Panel/Margin/VBox/HeaderRow/CloseButton


func _ready() -> void:
	close_button.connect("pressed", self, "hide_popup")
	link_button.connect("pressed", self, "_on_link_pressed")
	email_edit.connect("text_entered", self, "_on_email_submitted")
	password_edit.connect("text_entered", self, "_on_link_pressed")
	visible = false


## Show the dialog bound to the scene's FirebaseAuth node. The
## email field keeps whatever was typed before (retries); the
## password is always cleared.
func open(auth_node: Node) -> void:
	auth = auth_node
	link_attempted = false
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
	link_button.disabled = busy
	link_button.text = "Linking…" if busy else "Link account"
	status_label.text = str(auth.get_status())
	# A successful link makes the session carry an email; close
	# the dialog once that lands (only after our own submit —
	# the anonymous session has no email to begin with).
	var signed_email = auth.get_signed_in_email()
	if link_attempted and not busy and signed_email != null and not str(signed_email).empty():
		hide_popup()


func _on_link_pressed() -> void:
	if auth == null:
		return
	link_attempted = true
	# The Rust func validates email/password plus a confirmation
	# match; this dialog deliberately has a single password field,
	# so it is passed as its own confirmation.
	auth.link_account(email_edit.text, password_edit.text, password_edit.text)
