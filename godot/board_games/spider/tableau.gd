@tool
extends Control
## All ten Spider tableau columns in one scene. Owns the exact
## column positions (10 across, 16px margins, 12px gaps) and the
## shared row step so card rows line up across piles; the row step
## shrinks to fit the tallest pile, and the area is sized so even
## 20 rows would fit.
##
## The board pushes deal state via set_state() (array of card-info
## arrays, one per column) and card size via set_card_size(); clicks
## come back up as
## `card_input(event, pile, index)` / `slot_input(event, pile)`.
## @tool so the board's editor preview renders the tableau too.

signal card_input(event: InputEvent, pile: int, index: int)
signal slot_input(event: InputEvent, pile: int)

## Column metrics for this control; the board only pushes the card
## size, positions are derived here.
const EDGE_MARGIN := 16.0
const COL_GAP := 12.0
const TOP_GAP := 10.0
const ROW_GAP := 26.0
const ROW_STEP_MAX := 34.0
const MIN_STEP := 8.0
const BOTTOM_MARGIN := 8.0

## Preview defaults until the board calls set_card_size().
var _card_size := Vector2(72.0, 100.8)


func _ready() -> void:
	resized.connect(_layout_columns)
	for i in get_child_count():
		var pile = get_child(i)
		pile.setup(i)
		pile.card_input.connect(_on_pile_card_input.bind(i))
		pile.slot_input.connect(_on_pile_slot_input.bind(i))
	_layout_columns()


## Card size from the board's layout pass; repositions columns and
## propagates to every pile.
func set_card_size(card: Vector2) -> void:
	_card_size = card
	_layout_columns()


## Card width that fits `available_width` with all ten columns and
## the inter-column gaps inside the area. The board's layout pass
## uses this so cards grow with the window instead of staying at a
## fixed 72px desktop size.
func fit_card_width(available_width: float) -> float:
	return (available_width - EDGE_MARGIN * 2.0 - COL_GAP * 9.0) / 10.0


## Push a full tableau state: `piles[i]` is the array of card-info
## dictionaries for column i (bottom card first).
func set_state(piles: Array) -> void:
	for i in mini(get_child_count(), piles.size()):
		get_child(i).set_infos(piles[i])
	var max_count := 0
	for infos in piles:
		max_count = maxi(max_count, infos.size())
	var step := _row_step(max_count)
	for i in mini(get_child_count(), piles.size()):
		get_child(i).set_row_step(step)
	_layout_columns()


func pile_cards(pile: int) -> Array:
	return get_child(pile).get_card_nodes()


## Shared vertical step for all piles: capped at ROW_STEP_MAX like
## the old per-pile layout, shrunk only when the tallest pile would
## overflow the column area.
func _row_step(max_count: int) -> float:
	var avail := _column_height() - _card_size.y - BOTTOM_MARGIN
	if max_count <= 1 or avail <= 0.0:
		return ROW_STEP_MAX
	return clampf(minf(ROW_STEP_MAX, avail / float(max_count - 1)), MIN_STEP, ROW_STEP_MAX)


## Height available to a pile column: this rect minus the top card
## row and the gap below it.
func _column_height() -> float:
	return maxf(0.0, size.y - (TOP_GAP + _card_size.y + ROW_GAP))


func _layout_columns() -> void:
	var top := TOP_GAP + _card_size.y + ROW_GAP
	for i in get_child_count():
		var pile = get_child(i)
		pile.position = Vector2(EDGE_MARGIN + i * (_card_size.x + COL_GAP), top)
		pile.size = Vector2(_card_size.x, maxf(0.0, size.y - top))
		pile.set_card_size(_card_size)


## pile.card_input is (event, index); the bound pile index arrives
## last, so this handler takes (event, index, pile) and re-emits in
## the board-facing (event, pile, index) order.
func _on_pile_card_input(event: InputEvent, index: int, pile: int) -> void:
	card_input.emit(event, pile, index)


func _on_pile_slot_input(event: InputEvent, pile: int) -> void:
	slot_input.emit(event, pile)
