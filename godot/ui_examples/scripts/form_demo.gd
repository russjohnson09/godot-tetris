extends Control
## Form-in-scrollcontainer example (sign-up style).
##
## Patterns demonstrated:
## - The whole form lives in a vertical ScrollContainer inside a
##   CenterContainer with a minimum width, so it stays centered on
##   desktop and scrolls on portrait phones / with the keyboard open
## - LineEdits sized 56px tall (touch-friendly), email uses the
##   email keyboard type, passwords use secret = true
## - Inline validation with a single error label (no popups blocking input)
## - Enter submits from any field; Esc goes back

@onready var back_button: Button = $TopBar/BackButton
@onready var name_edit: LineEdit = %NameEdit
@onready var email_edit: LineEdit = %EmailEdit
@onready var password_edit: LineEdit = %PasswordEdit
@onready var confirm_edit: LineEdit = %ConfirmEdit
@onready var terms_check: CheckBox = $Scroll/CenterBox/Form/Margin/Inner/TermsRow/TermsCheck
@onready var error_label: Label = %ErrorLabel
@onready var submit_button: Button = %SubmitButton


func _ready() -> void:
	back_button.pressed.connect(_on_back_pressed)
	submit_button.pressed.connect(_on_submit_pressed)
	for field in [name_edit, email_edit, password_edit, confirm_edit]:
		field.text_submitted.connect(_on_submit_pressed.unbind(1))
		field.focus_entered.connect(_on_field_focused.bind(field))
		field.focus_exited.connect(_on_field_exited.bind(field))
	name_edit.grab_focus()


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("ui_cancel"):
		_on_back_pressed()


func _on_back_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")


func _on_field_focused(field: LineEdit) -> void:
	# Nudge the focused field into view above the mobile keyboard.
	await get_tree().process_frame
	var scroll: ScrollContainer = $Scroll
	var field_global := field.global_position
	var scroll_global := scroll.global_position
	var scroll_bottom := scroll_global.y + scroll.size.y
	var field_bottom := field_global.y + field.size.y
	if field_bottom > scroll_bottom - field.size.y:
		var delta := field_bottom - (scroll_bottom - field.size.y)
		scroll.scroll_vertical = clampi(scroll.scroll_vertical + int(delta), 0, 100000)


func _on_field_exited(_field: LineEdit) -> void:
	pass


func _on_submit_pressed() -> void:
	var errors: Array[String] = []
	if name_edit.text.strip_edges().is_empty():
		errors.append("Please enter a display name.")
	if not email_edit.text.contains("@") or not email_edit.text.contains("."):
		errors.append("Please enter a valid email address.")
	if password_edit.text.length() < 8:
		errors.append("Password must be at least 8 characters.")
	elif confirm_edit.text != password_edit.text:
		errors.append("Passwords do not match.")
	if not terms_check.button_pressed:
		errors.append("Please accept the terms of service.")

	if not errors.is_empty():
		error_label.text = "\n".join(errors)
		error_label.visible = true
		return

	error_label.visible = false
	submit_button.disabled = true
	submit_button.text = "Account created ✓ (demo)"
