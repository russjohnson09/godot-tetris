tool
extends Control
## The TriPeaks stock pile: a card back showing the remaining count
## as a badge. Hidden entirely when the stock can't be drawn from.
## Clicks forward the raw input event; the board decides what a
## click means.
##
## @tool so the board's editor preview can show the stock without
## running the game; input is inert there (the board guards).

signal input_event(event)

onready var card: TextureRect = $Card

var _can_draw := false
var _count := 0


func _ready() -> void:
	_apply()


## `can_draw` mirrors TriPeaksCore.can_draw_stock(); `count` is the
## stock pile size shown as the badge (hidden at 0).
func set_state(can_draw: bool, count: int) -> void:
	_can_draw = can_draw
	_count = count
	_apply()


## Forward the keyboard/gamepad selection ring to the inner card.
func set_selected(on: bool) -> void:
	if card != null and card.has_method("set_selected"):
		card.set_selected(on)


func _apply() -> void:
	if card == null:
		return
	card.visible = _can_draw
	if _can_draw:
		card.setup({"face_up": false, "svg": "Back01.svg"}, "Back01.svg")
		card.set_badge(str(_count) if _count > 0 else "")


func _gui_input(event: InputEvent) -> void:
	emit_signal("input_event", event)
