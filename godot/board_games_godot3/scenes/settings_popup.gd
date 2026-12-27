extends CanvasLayer
## Minimal settings dialog (scenes/settings_popup.tscn), opened
## from the game-select menu's Settings button. Currently holds a
## single "Show uid" toggle that decides whether the menu's
## signed-in line also prints the Firebase uid. All
## styling/layout lives in the .tscn; this script only wires the
## controls and reports the toggle back through the
## `show_uid_changed` signal, like the other popups report
## through `open(auth)`.

## Emitted when the user flips the uid-display toggle. The
## game-select page listens and re-renders its signed-in line.
signal show_uid_changed(show)

onready var show_uid_check: CheckBox = $Center/Panel/Margin/VBox/ShowUidCheck
onready var close_button: Button = $Center/Panel/Margin/VBox/HeaderRow/CloseButton


func _ready() -> void:
	close_button.connect("pressed", self, "hide_popup")
	show_uid_check.connect("toggled", self, "_on_show_uid_toggled")
	visible = false


## Show the dialog with the toggle initialised to the caller's
## current setting.
func open(show_uid: bool) -> void:
	show_uid_check.set_pressed_no_signal(show_uid)
	visible = true


func hide_popup() -> void:
	visible = false


func _on_show_uid_toggled(show: bool) -> void:
	emit_signal("show_uid_changed", show)


func _unhandled_input(event: InputEvent) -> void:
	if not visible or not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if key_event.pressed and not key_event.echo and key_event.scancode == KEY_ESCAPE:
		hide_popup()
		get_viewport().set_input_as_handled()
