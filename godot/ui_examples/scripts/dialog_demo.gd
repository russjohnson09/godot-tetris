extends Control
## Dialog / popup example.
##
## Patterns demonstrated:
## - Built-in AcceptDialog / ConfirmationDialog (centered automatically,
##   sized to content with a sane max width on small screens)
## - min_size on dialogs so buttons stay tappable on phones
## - Text input dialog: a LineEdit child of the AcceptDialog + the
##   dialog's confirmed signal; focus the field when shown
## - Results echoed to a label so the flow is visible without a debugger

@onready var back_button: Button = $TopBar/BackButton
@onready var confirm_button: Button = $Center/Scroll/VBox/ConfirmButton
@onready var info_button: Button = $Center/Scroll/VBox/InfoButton
@onready var input_button: Button = $Center/Scroll/VBox/InputButton
@onready var result_label: Label = %ResultLabel
@onready var confirm_dialog: ConfirmationDialog = $ConfirmDialog
@onready var info_dialog: AcceptDialog = $InfoDialog
@onready var input_dialog: AcceptDialog = $InputDialog
@onready var input_edit: LineEdit = %InputEdit


func _ready() -> void:
	back_button.pressed.connect(_on_back_pressed)
	confirm_button.pressed.connect(_on_confirm_pressed)
	info_button.pressed.connect(_on_info_pressed)
	input_button.pressed.connect(_on_input_pressed)

	confirm_dialog.confirmed.connect(_on_delete_confirmed)
	confirm_dialog.canceled.connect(_on_delete_canceled)
	info_dialog.confirmed.connect(_on_info_closed)
	input_dialog.confirmed.connect(_on_name_submitted)
	input_dialog.canceled.connect(func() -> void: _set_result("Name entry canceled."))
	input_edit.text_submitted.connect(func(_text: String) -> void: input_dialog.accept())

	# Keep dialogs comfortably sized on phones: a minimum size stops
	# Godot from shrinking them to unreadable slivers on narrow screens.
	for dialog in [confirm_dialog, info_dialog, input_dialog]:
		dialog.min_size = Vector2(340, 0)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed("ui_cancel"):
		_on_back_pressed()


func _on_back_pressed() -> void:
	get_tree().change_scene_to_file("res://main.tscn")


func _on_confirm_pressed() -> void:
	confirm_dialog.popup_centered()


func _on_delete_confirmed() -> void:
	_set_result("Save deleted. (demo)")


func _on_delete_canceled() -> void:
	_set_result("Deletion canceled — save kept.")


func _on_info_pressed() -> void:
	info_dialog.popup_centered()


func _on_info_closed() -> void:
	_set_result("Update dialog dismissed.")


func _on_input_pressed() -> void:
	input_edit.text = ""
	input_dialog.popup_centered()
	# Grab focus after the popup is shown so the mobile keyboard opens.
	await get_tree().process_frame
	input_edit.grab_focus()


func _on_name_submitted() -> void:
	var name := input_edit.text.strip_edges()
	_set_result("Display name set to: %s" % (name if not name.is_empty() else "(empty)"))


func _set_result(text: String) -> void:
	result_label.text = "Result: %s" % text
