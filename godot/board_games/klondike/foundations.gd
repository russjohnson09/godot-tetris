@tool
extends Control
## All four Klondike foundation piles in one row at the top-right
## of the board area. Each child is a foundation.tscn instance,
## ordered Spades, Hearts, Diamonds, Clubs; this script lays them
## out, pushes card state down from the board, and re-emits pile
## clicks with the suit index.
##
## The board owns the rules: it calls set_card_size() from its layout
## pass and show_card()/clear_card() whenever the deal changes.
## @tool so the board's editor preview renders foundations too.

signal pile_clicked(suit: int)

## Must match the board's pile metrics (board.gd MARGIN/ROW_GAP area).
const EDGE_MARGIN := 16.0
const PILE_GAP := 14.0
const TOP_OFFSET := 10.0


func _ready() -> void:
	resized.connect(_layout_piles)
	for i in mini(4, get_child_count()):
		var pile = get_child(i)
		pile.setup(i)
		pile.clicked.connect(_on_pile_clicked.bind(i))
	_layout_piles()


## Position/size the four piles across the top-right of this rect.
## `card` is the board's computed card size (card_w x card_h).
func set_card_size(card: Vector2) -> void:
	_card_size = card
	_layout_piles()


## Fallback card size used until the board calls set_card_size()
## (editor preview / standalone scene); matches card.tscn's
## preview minimum roughly (115 x 161 at 1.4 aspect).
var _card_size := Vector2(115.0, 161.0)


func _layout_piles() -> void:
	if _card_size == Vector2.ZERO or size.x <= 0.0:
		return
	var fx := size.x - EDGE_MARGIN - 4.0 * _card_size.x - 3.0 * PILE_GAP
	for i in mini(4, get_child_count()):
		var pile = get_child(i)
		pile.position = Vector2(fx + i * (_card_size.x + PILE_GAP), TOP_OFFSET)
		pile.size = _card_size


func get_pile(suit: int) -> Control:
	return get_child(suit)


func show_card(suit: int, info: Dictionary) -> void:
	get_child(suit).show_card(info)


func clear_card(suit: int) -> void:
	get_child(suit).clear_card()


func reset_highlights() -> void:
	for pile in get_children():
		pile.set_highlighted(false)


func _on_pile_clicked(suit: int) -> void:
	pile_clicked.emit(suit)
