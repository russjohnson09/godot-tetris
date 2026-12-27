tool
extends Control
## One Klondike tableau column: an invisible full-height hit area
## (drop target), a slot rectangle shown while the pile is empty,
## and a stack of card.tscn children positioned by row step.
##
## The parent tableau.tscn owns column placement and the shared row
## step (rows align across piles); this script owns the cards inside
## the column. Clicks forward to the board as `card_input` /
## `slot_input` signals carrying the card's core index.
##
## @tool so the board's editor preview can render piles without
## running the game; signals are inert there (the board guards).

signal card_input(event, index)
signal slot_input(event)

const CARD_SCENE = preload("res://klondike/card.tscn")
const ROW_STEP_MAX = 34.0

onready var slot: ColorRect = $Slot
onready var hit_area: ColorRect = $HitArea

## Face-down back pattern, pushed by the board's Settings "Card
## back" option; Back01.svg until then (matches card.tscn's
## default).
var _back := "Back01.svg"
var _infos: Array = []
var _cards: Array = []
## Preview defaults until tableau.tscn pushes real values; the board
## always calls set_card_size() from its layout pass.
var _card_size := Vector2(72.0, 100.8)
var _step := ROW_STEP_MAX


func _ready() -> void:
	hit_area.connect("gui_input", self, "_on_hit_input")
	_fit_slot()
	_rebuild_cards()


## Card-back svg from the board's Settings "Card back" option;
## rebuilds the pile so face-down cards pick up the new back.
func set_card_back(back: String) -> void:
	_back = back
	_rebuild_cards()


## Replace the pile's card infos (compacted by the board: empty
## dicts already removed) and rebuild the card nodes.
func set_infos(infos: Array) -> void:
	_infos = infos
	_rebuild_cards()


func set_card_size(card: Vector2) -> void:
	_card_size = card
	_fit_slot()
	_relayout()


## Vertical distance between consecutive card tops, shared by all
## seven piles so rows line up.
func set_row_step(step: float) -> void:
	_step = step
	_relayout()


func get_card_nodes() -> Array:
	return _cards


func reset_highlights() -> void:
	for c in _cards:
		c.set_highlighted(false)


func _fit_slot() -> void:
	if slot == null:
		return
	slot.rect_position = Vector2.ZERO
	slot.rect_size = _card_size
	_update_slot_visibility()


func _update_slot_visibility() -> void:
	if slot != null:
		slot.visible = _cards.empty()


func _rebuild_cards() -> void:
	for c in _cards:
		c.queue_free()
	_cards.clear()
	if not is_node_ready():
		return
	for i in _infos.size():
		_cards.append(_make_card(_infos[i], i))
	_update_slot_visibility()
	_relayout()


## Same construction as the board's old _card_node: preview minimum
## cleared, top-left anchors so position/size are absolute.
func _make_card(info: Dictionary, index: int) -> TextureRect:
	var card: TextureRect = CARD_SCENE.instance()
	card.rect_min_size = Vector2.ZERO
	card.set_anchors_preset(Control.PRESET_TOP_LEFT)
	# card.tscn grows both ways; pin growth to the top-left corner so
	# position/size assignments behave like plain offsets.
	card.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	card.grow_vertical = Control.GROW_DIRECTION_BEGIN
	card.setup(info, _back)
	# Every card is clickable: face-down cards forward their index too
	# so the board can reveal a pending flip or treat the tap as a
	# drop on the pile (drop is attempted before pick in board.gd).
	card.mouse_filter = Control.MOUSE_FILTER_STOP
	card.connect("gui_input", self, "_on_card_gui_input", [index])
	add_child(card)
	return card


func _relayout() -> void:
	for i in _cards.size():
		var c = _cards[i]
		# Size before position: card.tscn grows both ways, so setting
		# size after position would re-center the card on its old spot.
		c.rect_size = _card_size
		c.rect_position = Vector2(0.0, i * _step)


func _on_card_gui_input(event: InputEvent, index: int) -> void:
	emit_signal("card_input", event, index)


## Taps on the empty column area act as a drop target; double-clicks
## are ignored here (the board treats them as no-ops for slots).
func _on_hit_input(event: InputEvent) -> void:
	if not (event is InputEventMouseButton):
		return
	var mb := event as InputEventMouseButton
	if mb.pressed and mb.button_index == BUTTON_LEFT and not mb.doubleclick:
		emit_signal("slot_input", event)
		accept_event()
