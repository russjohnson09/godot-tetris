tool
extends Control
## All seven Klondike tableau columns in one scene. Owns the exact
## column positions (7 across, 16px margins, 12px gaps) and the
## shared row step so card rows line up across piles; the row step
## shrinks to fit the tallest pile — 19 cards is the real maximum
## (6 buried under a full 13-card King-to-Ace run), and the area is
## sized so even 20 rows would fit.
##
## The board pushes deal state via set_state() (array of 7 card-info
## arrays) and card size via set_card_size(); clicks come back up as
## `card_input(event, pile, index)` / `slot_input(event, pile)`.
## @tool so the board's editor preview renders the tableau too.

signal card_input(event, pile, index)
signal slot_input(event, pile)

## Left margin matches the board's (board.gd MARGIN); column pitch
## arrives via set_column_pitch() so all rows share it.
const EDGE_MARGIN = 16.0
const TOP_GAP = 10.0
const ROW_GAP = 26.0
## Spec row step as a fraction of card height: 34px tops on the
## spec's 126px card, scaled with the card so the overlap ratio
## holds at any board size.
const ROW_STEP_RATIO = 34.0 / 126.0
const MIN_STEP = 8.0
const BOTTOM_MARGIN = 8.0

## Preview defaults until the board calls set_card_size().
var _card_size := Vector2(90.0, 126.0)
## Column pitch pushed by the board (card width + gap); falls back
## to the spec ratio at the default card size until then.
var _pitch := 120.0
## Row step most recently pushed to the piles by set_state(); the
## board's drag ghost fan reads it so a grabbed run keeps the same
## on-screen spacing it had in the pile.
var current_row_step := _card_size.y * ROW_STEP_RATIO


func _ready() -> void:
	connect("resized", self, "_layout_columns")
	for i in min(7, get_child_count()):
		var pile = get_child(i)
		pile.connect("card_input", self, "_on_pile_card_input", [i])
		pile.connect("slot_input", self, "_on_pile_slot_input", [i])
	_layout_columns()


## Card size from the board's layout pass; repositions columns and
## propagates to every pile.
func set_card_size(card: Vector2) -> void:
	_card_size = card
	_layout_columns()


## Distance between column origins, pushed by the board so the
## tableau, stock/waste and foundations share one pitch.
func set_column_pitch(pitch: float) -> void:
	_pitch = pitch
	_layout_columns()


## Push a full tableau state: `piles[i]` is the array of card-info
## dictionaries for column i (bottom card first).
func set_state(piles: Array) -> void:
	for i in min(7, piles.size()):
		get_child(i).set_infos(piles[i])
	var max_count := 0
	for infos in piles:
		max_count = max(max_count, infos.size())
	var step := _row_step(max_count)
	current_row_step = step
	for i in min(7, get_child_count()):
		get_child(i).set_row_step(step)
	_layout_columns()


## Card-back svg from the board's Settings "Card back" option;
## forwarded to every pile so face-down cards re-render with it.
func set_card_back(back: String) -> void:
	for i in min(7, get_child_count()):
		get_child(i).set_card_back(back)


func pile_cards(pile: int) -> Array:
	return get_child(pile).get_card_nodes()


func reset_highlights() -> void:
	for pile in get_children():
		pile.reset_highlights()


## Shared vertical step for all piles: capped at the spec's row-step
## ratio of card height, shrunk only when the tallest pile would
## overflow the column area.
func _row_step(max_count: int) -> float:
	var step_max := _card_size.y * ROW_STEP_RATIO
	var avail := _column_height() - _card_size.y - BOTTOM_MARGIN
	if max_count <= 1 or avail <= 0.0:
		return step_max
	return clamp(min(step_max, avail / float(max_count - 1)), MIN_STEP, step_max)


## Height available to a pile column: this rect minus the top card
## row and the gap below it.
func _column_height() -> float:
	return max(0.0, rect_size.y - (TOP_GAP + _card_size.y + ROW_GAP))


func _layout_columns() -> void:
	var top := TOP_GAP + _card_size.y + ROW_GAP
	for i in min(7, get_child_count()):
		var pile = get_child(i)
		pile.rect_position = Vector2(EDGE_MARGIN + i * _pitch, top)
		pile.rect_size = Vector2(_card_size.x, max(0.0, rect_size.y - top))
		pile.set_card_size(_card_size)


## pile.card_input is (event, index); the bound pile index arrives
## last, so this handler takes (event, index, pile) and re-emits in
## the board-facing (event, pile, index) order.
func _on_pile_card_input(event: InputEvent, index: int, pile: int) -> void:
	emit_signal("card_input", event, pile, index)


func _on_pile_slot_input(event: InputEvent, pile: int) -> void:
	emit_signal("slot_input", event, pile)
