tool
extends Control
## The Klondike top row: the stock pile and the waste fan, side by
## side under the top bar. Owns their exact positions (16px left
## margin, 10px top gap, one column pitch between stock and waste)
## and forwards their raw input events to the board.
##
## The board pushes state via set_stock_state() / set_waste_state()
## and card size via set_card_size(); clicks come back up as
## `stock_input(event)` / `waste_input(event)`.
## @tool so the board's editor preview renders the row too.

signal stock_input(event)
signal waste_input(event)

## Left margin and top gap match the board's (board.gd MARGIN);
## column pitch arrives via set_column_pitch() so the stock/waste
## sit over tableau columns 1 and 2
## (see docs/game_docs/gdd/klondike/BOARD_SETUP.MD).
const EDGE_MARGIN = 16.0
const TOP_GAP = 10.0

## Preview defaults until the board calls set_card_size().
var _card_size := Vector2(90.0, 126.0)
## Column pitch pushed by the board; 120px matches the spec ratio
## at the default card size until then.
var _pitch := 120.0


func _ready() -> void:
	connect("resized", self, "_layout")
	get_node("Stock").connect("input_event", self, "_on_stock_input")
	get_node("Waste").connect("input_event", self, "_on_waste_input")
	_layout()


func set_card_size(card: Vector2) -> void:
	_card_size = card
	_layout()


## Distance between column origins, pushed by the board so the
## stock/waste share the tableau's pitch.
func set_column_pitch(pitch: float) -> void:
	_pitch = pitch
	_layout()


func set_stock_state(can_draw: bool, count: int) -> void:
	get_node("Stock").set_state(can_draw, count)


## Card-back svg from the board's Settings "Card back" option;
## forwarded to the stock pile (the only face-down card here —
## waste cards are always face-up).
func set_card_back(back: String) -> void:
	get_node("Stock").set_card_back(back)


## `infos` is the full waste pile bottom-to-top; waste.tscn shows
## only the last few cards.
func set_waste_state(infos: Array) -> void:
	get_node("Waste").set_state(infos)


## The clickable top waste card node (null when empty) — the board
## registers it for selection highlighting.
func waste_top_card():
	return get_node("Waste").top_card()


func reset_highlights() -> void:
	get_node("Waste").reset_highlights()


func _layout() -> void:
	var stock: Control = get_node("Stock")
	var waste: Control = get_node("Waste")
	stock.rect_position = Vector2(EDGE_MARGIN, TOP_GAP)
	stock.rect_size = _card_size
	# The waste origin is the top card's left edge; fanned cards
	# extend left of it inside waste.tscn.
	waste.rect_position = Vector2(EDGE_MARGIN + _pitch, TOP_GAP)
	waste.rect_size = Vector2(_card_size.x, _card_size.y)
	waste.set_card_size(_card_size)


func _on_stock_input(event: InputEvent) -> void:
	emit_signal("stock_input", event)


func _on_waste_input(event: InputEvent) -> void:
	emit_signal("waste_input", event)
