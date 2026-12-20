@tool
extends Control
## The Klondike top row: the stock pile and the waste fan, side by
## side under the top bar. Owns their exact positions (16px left
## margin, 10px top gap, 14px between stock and waste origin) and
## forwards their raw input events to the board.
##
## The board pushes state via set_stock_state() / set_waste_state()
## and card size via set_card_size(); clicks come back up as
## `stock_input(event)` / `waste_input(event)`.
## @tool so the board's editor preview renders the row too.

signal stock_input(event: InputEvent)
signal waste_input(event: InputEvent)

## Must match the board's top-row metrics (board.gd MARGIN/top).
const EDGE_MARGIN := 16.0
const TOP_GAP := 10.0
const WASTE_GAP := 14.0

## Preview defaults until the board calls set_card_size().
var _card_size := Vector2(72.0, 100.8)


func _ready() -> void:
	resized.connect(_layout)
	get_node("Stock").input_event.connect(_on_stock_input)
	get_node("Waste").input_event.connect(_on_waste_input)
	_layout()


func set_card_size(card: Vector2) -> void:
	_card_size = card
	_layout()


func set_stock_state(can_draw: bool, count: int) -> void:
	get_node("Stock").set_state(can_draw, count)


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
	stock.position = Vector2(EDGE_MARGIN, TOP_GAP)
	stock.size = _card_size
	# The waste origin is the top card's left edge; fanned cards
	# extend left of it inside waste.tscn.
	waste.position = Vector2(EDGE_MARGIN + _card_size.x + WASTE_GAP, TOP_GAP)
	waste.size = Vector2(_card_size.x, _card_size.y)
	waste.set_card_size(_card_size)


func _on_stock_input(event: InputEvent) -> void:
	stock_input.emit(event)


func _on_waste_input(event: InputEvent) -> void:
	waste_input.emit(event)
