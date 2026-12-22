extends CanvasLayer
## Online play popup (scenes/online_popup.tscn): display name,
## host game name, session code entry, the hosted-games list
## (newest first, tap/click to select / double-click to join),
## and the optional Firebase email/password sign-in/sign-up
## form -- the Godot equivalent of the ggez app's egui popup
## (rust/checkers/app/src/online_popup.rs), but as a real scene:
## every control, label and layout constant lives in the .tscn,
## so the login / game-selection UI can be restyled without
## touching this script. This script only wires the controls to
## the Rust core's funcs (start_host/start_join/refresh_hosted_games
## + status getters) and the shared FirebaseAuth extension node's
## funcs (sign_in/sign_up/sign_out/prepare_for_signalling + status
## getters), and polls their status each frame while open, like
## godot_openrouter_chat polls its chat core.
##
## Mobile layout (reworked from the old fixed-size, centered
## 460px panel that overflowed/clipped on phone screens): the
## panel now fills the window (minus a 12px margin) on any
## screen, the form itself lives in a vertical ScrollContainer
## so every field is reachable by scrolling, and the header
## (title + always-visible Close), the status line and the
## Host/Join buttons stay pinned outside the scroll area.
## Text fields/buttons have >=48px minimum heights, larger
## fonts, and Host/Join are stacked full-width instead of
## squeezed side by side, so nothing truncates on narrow
## screens. The password fields are proper password fields on
## mobile: `secret` masking *and* the password virtual-keyboard
## type (so the on-screen keyboard does not autocorrect /
## autocapitalize a password or offer suggestions for it), set
## in the scene and re-asserted in `_configure_auth_fields()`,
## plus a Show-password toggle for checking what was typed.
## Focusing a text field scrolls it fully into view
## (keeping it clear of the on-screen keyboard), and on
## touchscreens the popup no longer grabs keyboard focus
## (popping the keyboard up) just for being opened.
## Controls below are wired by their paths from this scene's
## root (restyling values in the .tscn cannot break them).
##
## Opening is driven by the core's open_online_popup signal
## (start menu's Online button / O key); it hides on
## network_game_started, the Close button, or Esc. While open it
## tells the core via set_popup_open so board input stays out of
## the way (its dim backdrop also consumes clicks). Field
## length caps and rules mirror the ggez popup; the
## authoritative validation lives in the Rust core.

var core: Node = null
## The shared FirebaseAuth extension node (firebase_auth_godot):
## owns sign-in/session/token-refresh. Optional so the popup
## still works (signed-out) in scenes that have not added one.
var auth: Node = null

var last_games_version: int = -1
var was_signing_in: bool = false
## Last-writer-wins status line: the auth node and the checkers
## core each keep their own status string, so remember which one
## changed most recently and show that one's current text (the
## old single popup_status did exactly this in Rust).
var auth_status_text: String = ""
var core_status_text: String = ""
var status_source: String = ""

@onready var signed_in_label: Label = $Root/Panel/Margin/VBox/SignedInLabel
@onready var sign_out_button: Button = $Root/Panel/Margin/VBox/SignOutButton
@onready var name_edit: LineEdit = $Root/Panel/Margin/VBox/Scroll/FormVBox/NameEdit
@onready var game_name_edit: LineEdit = $Root/Panel/Margin/VBox/Scroll/FormVBox/GameNameRow/GameNameEdit
@onready var session_edit: LineEdit = $Root/Panel/Margin/VBox/Scroll/FormVBox/SessionEdit
@onready var refresh_button: Button = $Root/Panel/Margin/VBox/Scroll/FormVBox/ListHeader/RefreshButton
@onready var list_status_label: Label = $Root/Panel/Margin/VBox/Scroll/FormVBox/ListHeader/ListStatusLabel
@onready var games_list: ItemList = $Root/Panel/Margin/VBox/Scroll/FormVBox/GamesList
@onready var auth_mode_option: OptionButton = $Root/Panel/Margin/VBox/Scroll/FormVBox/AuthModeOption
@onready var email_edit: LineEdit = $Root/Panel/Margin/VBox/Scroll/FormVBox/EmailEdit
@onready var password_edit: LineEdit = $Root/Panel/Margin/VBox/Scroll/FormVBox/PasswordEdit
@onready var confirm_label: Label = $Root/Panel/Margin/VBox/Scroll/FormVBox/ConfirmLabel
@onready var confirm_edit: LineEdit = $Root/Panel/Margin/VBox/Scroll/FormVBox/ConfirmEdit
@onready var show_password_check: CheckBox = $Root/Panel/Margin/VBox/Scroll/FormVBox/ShowPasswordCheck
@onready var auth_submit_button: Button = $Root/Panel/Margin/VBox/Scroll/FormVBox/AuthSubmitButton
@onready var host_button: Button = $Root/Panel/Margin/VBox/HostButton
@onready var join_button: Button = $Root/Panel/Margin/VBox/JoinButton
@onready var status_label: Label = $Root/Panel/Margin/VBox/StatusLabel
@onready var close_button: Button = $Root/Panel/Margin/VBox/HeaderRow/CloseButton
@onready var scroll: ScrollContainer = $Root/Panel/Margin/VBox/Scroll


func _ready() -> void:
	_configure_auth_fields()
	$Root/Panel/Margin/VBox/Scroll/FormVBox/GameNameRow/RandomButton.pressed.connect(_on_random_pressed)
	close_button.pressed.connect(hide_popup)
	refresh_button.pressed.connect(_on_refresh_pressed)
	games_list.item_selected.connect(_on_game_selected)
	games_list.item_activated.connect(_on_game_double_clicked)
	auth_mode_option.add_item("Sign in")
	auth_mode_option.add_item("Sign up")
	auth_mode_option.add_item("Link account")
	auth_mode_option.item_selected.connect(_on_auth_mode_selected)
	email_edit.text_submitted.connect(func(_text: String) -> void: password_edit.grab_focus())
	password_edit.text_submitted.connect(func(_text: String) -> void: _on_auth_submit_pressed())
	confirm_edit.text_submitted.connect(func(_text: String) -> void: _on_auth_submit_pressed())
	session_edit.text_submitted.connect(func(_text: String) -> void: _on_join_pressed())
	auth_submit_button.pressed.connect(_on_auth_submit_pressed)
	show_password_check.toggled.connect(_on_show_password_toggled)
	host_button.pressed.connect(_on_host_pressed)
	join_button.pressed.connect(_on_join_pressed)
	sign_out_button.pressed.connect(_on_sign_out_pressed)
	# Tapping a field that is below the scroll fold (or would
	# hide behind the on-screen keyboard) scrolls it to the top
	# of the scroll area so it can actually be filled in.
	for edit in [name_edit, game_name_edit, session_edit, email_edit, password_edit, confirm_edit]:
		edit.focus_entered.connect(_scroll_to_focused.bind(edit))
	_set_confirm_visible(false)
	visible = false


## Make the auth fields proper typed fields (also set in the
## .tscn; re-asserted here so the masking/keyboard behaviour
## does not silently depend on scene data alone): `secret`
## masks the password glyphs, and KEYBOARD_TYPE_PASSWORD stops
## the mobile on-screen keyboard from autocorrecting,
## autocapitalizing or suggesting a password (with the default
## keyboard type it stays a plain-text field as far as the IME
## is concerned). The email field gets the email keyboard for
## the same mobile-usability reasons.
func _configure_auth_fields() -> void:
	email_edit.virtual_keyboard_type = LineEdit.KEYBOARD_TYPE_EMAIL_ADDRESS
	for edit in [password_edit, confirm_edit]:
		edit.secret = true
		edit.virtual_keyboard_type = LineEdit.KEYBOARD_TYPE_PASSWORD


## Show/hide the typed password in both password fields (the
## virtual keyboard stays the password type either way; this
## only turns the engine's glyph masking off while ticked).
func _on_show_password_toggled(pressed: bool) -> void:
	password_edit.secret = not pressed
	confirm_edit.secret = not pressed


## Back to masked passwords, checkbox unticked — used whenever
## the password text is cleared (sign-out, successful sign-in)
## and on opening, so a password is never left showing.
func _hide_passwords() -> void:
	show_password_check.set_pressed_no_signal(false)
	password_edit.secret = true
	confirm_edit.secret = true


func bind_core(new_core: Node, auth_node: Node = null) -> void:
	core = new_core
	auth = auth_node
	core.open_online_popup.connect(show_popup)
	core.network_game_started.connect(hide_popup)
	# Pre-filled (editable) autogenerated hosted-game name, as in
	# the ggez popup.
	game_name_edit.text = String(core.generate_game_name())


func show_popup() -> void:
	if core == null:
		return
	visible = true
	core.set_popup_open(true)
	_hide_passwords()
	# A restored/saved sign-in knows the address already; pre-fill
	# it so re-signing-in after a terminal expiry (or just
	# checking which account is saved) needs no typing on mobile.
	var known_email := String(auth.get_signed_in_email()) if auth != null else ""
	if email_edit.text.is_empty() and not known_email.is_empty():
		email_edit.text = known_email
	var list_token = _signalling_token("refresh the list")
	if list_token != null:
		core.refresh_hosted_games(list_token)
	last_games_version = -1
	# Park the form at the top (name field first).
	scroll.scroll_vertical = 0
	# On touchscreens grabbing focus pops the on-screen keyboard
	# up immediately, covering the form before the user has even
	# chosen what to fill in; let them tap a field first instead.
	if not DisplayServer.is_touchscreen_available():
		_focus_name_when_settled()


## Grabbing focus in the same frame the popup becomes visible
## (before layout has settled) makes ScrollContainer's own
## follow-focus mis-scroll the form, so wait a couple of frames
## and restart from the top before focusing the name field.
func _focus_name_when_settled() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	if visible and core != null:
		scroll.scroll_vertical = 0
		name_edit.grab_focus()


## Scroll so `edit` is fully inside the scroll viewport (the
## minimum amount, so fields the user tapped where they were
## do not jump around): its position within the scrolling
## content is its distance below the scroll area's top plus
## the current scroll offset.
func _scroll_to_focused(edit: LineEdit) -> void:
	# Deferred so a just-shown confirm field / resized layout is
	# settled before measuring.
	call_deferred("_apply_scroll_to_focused", edit)


func _apply_scroll_to_focused(edit: LineEdit) -> void:
	if not visible or not is_instance_valid(edit) or not edit.visible:
		return
	var content_top := int(edit.global_position.y - scroll.global_position.y) + scroll.scroll_vertical
	var content_bottom := content_top + int(edit.size.y)
	var view_top := scroll.scroll_vertical
	var view_bottom := view_top + int(scroll.size.y)
	var target := view_top
	if content_top < view_top:
		target = content_top - 8
	elif content_bottom > view_bottom:
		target = content_bottom - int(scroll.size.y) + 8
	var max_scroll := int(scroll.get_v_scroll_bar().max_value)
	scroll.scroll_vertical = clampi(target, 0, max_scroll)


## Open the popup already in "Link account" mode — used by the
## game-select menu's Link button for anonymous sessions. Falls
## back to the default mode when the session is not anonymous
## (the auth node refuses the link anyway, but the UI should not
## offer it).
func show_link_form() -> void:
	show_popup()
	if auth != null and bool(auth.is_anonymous()):
		auth_mode_option.select(2)
		_on_auth_mode_selected(2)


func hide_popup() -> void:
	visible = false
	if core != null:
		core.set_popup_open(false)


func _unhandled_input(event: InputEvent) -> void:
	if not visible or not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if key_event.pressed and not key_event.echo and key_event.keycode == KEY_ESCAPE:
		hide_popup()
		get_viewport().set_input_as_handled()


func _process(_delta: float) -> void:
	if core == null or not visible:
		return
	_refresh_auth_state()
	_refresh_list_state()


func _refresh_auth_state() -> void:
	# Auth status/buttons track the FirebaseAuth node's request
	# state; the checkers core only owns host/join/list statuses.
	var signing_in: bool = bool(auth.is_signing_in()) if auth != null else false
	var signed_in_email := String(auth.get_signed_in_email()) if auth != null else ""
	# Anonymous/temp sessions carry no email but are a real
	# signed-in session (a refresh token is held).
	var has_session: bool = bool(auth.has_session()) if auth != null else false
	if was_signing_in and not signing_in and (not signed_in_email.is_empty() or has_session):
		password_edit.text = ""
		confirm_edit.text = ""
		_hide_passwords()
	was_signing_in = signing_in
	auth_submit_button.disabled = signing_in
	if signing_in:
		auth_submit_button.text = "Linking…" if _is_link() else ("Signing up…" if _is_sign_up() else "Signing in…")
	else:
		auth_submit_button.text = "Link account" if _is_link() else ("Sign up" if _is_sign_up() else "Sign in")
	# Linking only makes sense for an anonymous session; keep the
	# option visible but inert otherwise so the form layout stays
	# put when the session state changes.
	var anonymous: bool = auth != null and bool(auth.is_anonymous())
	auth_mode_option.set_item_disabled(2, not anonymous)
	if not anonymous and _is_link():
		auth_mode_option.select(0)
		_set_confirm_visible(false)
	host_button.disabled = signing_in
	join_button.disabled = signing_in
	var signed_in_desc := ""
	if not signed_in_email.is_empty():
		signed_in_desc = "Signed in as %s" % signed_in_email
	elif has_session:
		var uid := String(auth.get_user_id()) if auth != null else ""
		signed_in_desc = ("Signed in (anonymous, uid %s)" % uid) if not uid.is_empty() else "Signed in (anonymous)"
	signed_in_label.text = signed_in_desc
	# Signing out forgets the saved session on this device (the
	# auth node deletes the stored refresh token); only offer it
	# while actually signed in, never mid-request.
	sign_out_button.visible = has_session and not signing_in
	# The auth node and the core keep separate status strings;
	# show whichever changed most recently (last-writer-wins, as
	# the old single Rust-side popup_status did).
	var new_auth_status := String(auth.get_status()) if auth != null else ""
	var new_core_status := String(core.get_popup_status())
	if new_auth_status != auth_status_text:
		auth_status_text = new_auth_status
		status_source = "auth"
	if new_core_status != core_status_text:
		core_status_text = new_core_status
		status_source = "core"
	var status := ""
	if status_source == "auth":
		status = auth_status_text if not auth_status_text.is_empty() else core_status_text
	else:
		status = core_status_text if not core_status_text.is_empty() else auth_status_text
	status_label.text = status if not status.is_empty() else "Login is optional: hosting/joining without signing in still works wherever the Firestore rules allow it."


func _refresh_list_state() -> void:
	var listing: bool = bool(core.is_listing_games())
	refresh_button.disabled = listing
	refresh_button.text = "Refreshing…" if listing else "Refresh list"
	list_status_label.text = String(core.get_list_status())
	var version: int = int(core.get_hosted_games_version())
	if version != last_games_version:
		last_games_version = version
		_rebuild_games_list()


func _rebuild_games_list() -> void:
	games_list.clear()
	var count: int = int(core.get_hosted_game_count())
	for i in range(count):
		var game: Dictionary = core.get_hosted_game(i)
		var host := String(game.get("host_name", ""))
		if host.strip_edges().is_empty():
			host = "unknown host"
		var row := "%s · host %s · %s" % [String(game.get("game_name", "")), host, _short_timestamp(String(game.get("created_at", "")))]
		var index := games_list.add_item(row)
		games_list.set_item_metadata(index, game.get("session", ""))


func _short_timestamp(rfc3339: String) -> String:
	# Same shortening as the ggez popup: date + HH:MM, else raw/unknown.
	var trimmed := rfc3339.strip_edges()
	if trimmed.is_empty():
		return "unknown time"
	return trimmed.left(16).replace("T", " ")


func _is_sign_up() -> bool:
	return auth_mode_option.selected == 1


func _is_link() -> bool:
	return auth_mode_option.selected == 2


func _set_confirm_visible(visible_: bool) -> void:
	confirm_label.visible = visible_
	confirm_edit.visible = visible_


func _on_random_pressed() -> void:
	game_name_edit.text = String(core.generate_game_name())


func _on_refresh_pressed() -> void:
	var token = _signalling_token("refresh the list")
	if token != null:
		core.refresh_hosted_games(token)


func _on_auth_mode_selected(_index: int) -> void:
	# The confirmation only makes sense for the sign-up it was
	# typed for; drop it on every mode switch (mirrors the popup).
	confirm_edit.text = ""
	_set_confirm_visible(_is_sign_up() or _is_link())
	auth_submit_button.text = "Link account" if _is_link() else ("Sign up" if _is_sign_up() else "Sign in")
	# The confirm field just appeared below the fold; when the
	# user taps into it, _scroll_to_focused brings it into view.


func _on_auth_submit_pressed() -> void:
	if auth == null:
		return
	if _is_link():
		auth.link_account(email_edit.text, password_edit.text, confirm_edit.text)
	elif _is_sign_up():
		auth.sign_up(email_edit.text, password_edit.text, confirm_edit.text)
	else:
		auth.sign_in(email_edit.text, password_edit.text)


func _on_sign_out_pressed() -> void:
	if auth != null:
		auth.sign_out()
	password_edit.text = ""
	confirm_edit.text = ""
	_hide_passwords()


## Ask the FirebaseAuth node for the ID token a token-authorized
## backend call needs, applying its wait-and-retry gating: returns
## the token to pass to the checkers core ("" = signed-out), or
## null when a sign-in refresh is in flight — the auth node's own
## status line already tells the user to retry in a moment.
func _signalling_token(action: String):
	if auth == null:
		return ""
	var result: Dictionary = auth.prepare_for_signalling(action)
	if not bool(result.get("ok", false)):
		return null
	return String(result.get("token", ""))


func _on_host_pressed() -> void:
	# On success the extension emits network_game_started, which
	# hides the popup; on failure its status line explains why.
	var token = _signalling_token("host")
	if token == null:
		return
	core.start_host(name_edit.text, game_name_edit.text, token)


func _on_join_pressed() -> void:
	var token = _signalling_token("join")
	if token == null:
		return
	core.start_join(name_edit.text, session_edit.text, token)


func _on_game_selected(index: int) -> void:
	session_edit.text = str(games_list.get_item_metadata(index))


func _on_game_double_clicked(index: int) -> void:
	_on_game_selected(index)
	_on_join_pressed()
