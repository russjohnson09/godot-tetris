tool
extends Control
## The Klondike waste pile: up to WASTE_FAN face-up cards fanned
## leftward from the pile origin, only the top (rightmost) card
## clickable. Clicks on the top card forward the raw input event;
## the board decides what a click means.
##
## @tool so the board's editor preview can show the waste without
## running the game; input is inert there (the board guards).

signal input_event(event)

const CARD_SCENE = preload("res://klondike/card.tscn")
const WASTE_FAN = 1 ## waste cards visible at once (3 for draw-3)
const WASTE_FAN_OFFSET = 24.0 ## horizontal px between fanned cards

var _infos: Array = []
var _cards: Array = []
## Preview defaults until stock_waste.tscn pushes the real size.
var _card_size := Vector2(90.0, 126.0)


func _ready() -> void:
	_rebuild_cards()


func set_card_size(card: Vector2) -> void:
	_card_size = card
	_relayout()


## Push the full waste pile (bottom card first); only the last
## WASTE_FAN entries are shown.
func set_state(infos: Array) -> void:
	_infos = infos
	_rebuild_cards()


## The top (rightmost, clickable) waste card node, or null when the
## waste is empty — used by the board for selection highlighting.
func top_card():
	return _cards[_cards.size() - 1] if _cards.size() > 0 else null


func reset_highlights() -> void:
	for c in _cards:
		c.set_highlighted(false)


func _rebuild_cards() -> void:
	for c in _cards:
		c.queue_free()
	_cards.clear()
	if not is_node_ready():
		return
	var first := max(0, _infos.size() - WASTE_FAN)
	for j in range(first, _infos.size()):
		_cards.append(_make_card(_infos[j], j == _infos.size() - 1))
	_relayout()


## Same construction as the board's old _card_node: preview minimum
## cleared, top-left anchors so position/size are absolute, clickable
## only for the top card.
func _make_card(info: Dictionary, clickable: bool) -> TextureRect:
	var card: TextureRect = CARD_SCENE.instance()
	card.rect_min_size = Vector2.ZERO
	card.set_anchors_preset(Control.PRESET_TOP_LEFT)
	# card.tscn grows both ways; pin growth to the top-left corner so
	# position/size assignments behave like plain offsets.
	card.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	card.grow_vertical = Control.GROW_DIRECTION_BEGIN
	card.setup(info, "Back01.svg")
	card.mouse_filter = (
		Control.MOUSE_FILTER_STOP if clickable else Control.MOUSE_FILTER_IGNORE
	)
	if clickable:
		card.connect("gui_input", self, "_on_card_gui_input")
	add_child(card)
	return card


## Rightmost card sits at the pile origin; earlier fanned cards
## step left by WASTE_FAN_OFFSET, matching the old waste fan.
func _relayout() -> void:
	var n := _cards.size()
	for k in n:
		var c = _cards[k]
		# Size before position: card.tscn grows both ways, so setting
		# size after position would re-center the card on its old spot.
		c.rect_size = _card_size
		c.rect_position = Vector2((k - (n - 1)) * WASTE_FAN_OFFSET, 0.0)


func _on_card_gui_input(event: InputEvent) -> void:
	emit_signal("input_event", event)
