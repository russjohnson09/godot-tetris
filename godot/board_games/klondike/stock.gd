@tool
extends Control
## The Klondike stock pile: a card back showing the remaining count
## as a badge. Hidden entirely when the stock can't be drawn from
## (empty stock and empty waste). Clicks forward the raw input
## event; the board decides what a click means.
##
## @tool so the board's editor preview can show the stock without
## running the game; input is inert there (the board guards).

signal input_event(event: InputEvent)

@onready var card: TextureRect = $Card

var _can_draw := false
var _count := 0
## Card-back svg pushed by the board's Settings "Card back" option.
var _back := "Back01.svg"


func _ready() -> void:
	_apply()


## `can_draw` mirrors KlondikeCore.can_draw_stock(); `count` is the
## stock pile size shown as the badge (hidden at 0, matching the
## old board behavior for a recyclable empty stock).
func set_state(can_draw: bool, count: int) -> void:
	_can_draw = can_draw
	_count = count
	_apply()


## Card-back svg from the board's Settings "Card back" option;
## re-applies so a visible stock card picks up the new back.
func set_card_back(back: String) -> void:
	_back = back
	_apply()


func _apply() -> void:
	if card == null:
		return
	card.visible = _can_draw
	if _can_draw:
		card.setup({"face_up": false, "svg": _back}, _back)
		card.set_badge(str(_count) if _count > 0 else "")


func _gui_input(event: InputEvent) -> void:
	input_event.emit(event)
