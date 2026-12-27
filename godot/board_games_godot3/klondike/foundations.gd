tool
extends Control
## All four Klondike foundation piles in one row at the top of the
## board area, aligned to tableau columns 4–7 (column 3 stays clear
## per docs/game_docs/gdd/klondike/BOARD_SETUP.MD). Each child is a
## foundation.tscn instance. The piles are interchangeable display
## slots — the board decides which suit each one shows. This script
## lays them out, pushes card state down from the board, and
## re-emits pile presses with the slot index.
##
## The board owns the rules: it calls set_card_size() from its layout
## pass and show_card()/clear_card() whenever the deal changes.
## @tool so the board's editor preview renders foundations too.

signal pile_input(event, pile)

## Left margin matches the board's (board.gd MARGIN); column pitch
## arrives via set_column_pitch() so the foundations share the
## tableau's.
const EDGE_MARGIN = 16.0
const TOP_OFFSET = 10.0
## First foundation sits over tableau column 4, i.e. three column
## pitches right of the left edge.
const FIRST_COLUMN = 3


func _ready() -> void:
	connect("resized", self, "_layout_piles")
	for i in min(4, get_child_count()):
		var pile = get_child(i)
		pile.connect("card_input", self, "_on_pile_input", [i])
	_layout_piles()


## Position the four piles on tableau columns 4–7: same left margin
## and column pitch as the tableau, so the rightmost foundation's
## right edge is flush with the rightmost column's.
## `card` is the board's computed card size (card_w x card_h).
func set_card_size(card: Vector2) -> void:
	_card_size = card
	_layout_piles()


## Fallback card size used until the board calls set_card_size()
## (editor preview / standalone scene); the spec's 90x126 card
## (docs/game_docs/gdd/klondike/BOARD_SETUP.MD).
var _card_size := Vector2(90.0, 126.0)
## Column pitch pushed by the board; 120px matches the spec ratio
## at the default card size until then.
var _pitch := 120.0


## Distance between column origins, pushed by the board so the
## foundations share the tableau's pitch.
func set_column_pitch(pitch: float) -> void:
	_pitch = pitch
	_layout_piles()


func _layout_piles() -> void:
	if _card_size == Vector2.ZERO or rect_size.x <= 0.0:
		return
	var fx := EDGE_MARGIN + FIRST_COLUMN * _pitch
	for i in min(4, get_child_count()):
		var pile = get_child(i)
		pile.rect_position = Vector2(fx + i * _pitch, TOP_OFFSET)
		pile.rect_size = _card_size


func get_pile(pile: int) -> Control:
	return get_child(pile) as Control


func show_card(pile: int, info: Dictionary) -> void:
	get_child(pile).show_card(info)


func clear_card(pile: int) -> void:
	get_child(pile).clear_card()


func reset_highlights() -> void:
	for pile in get_children():
		pile.set_highlighted(false)


func _on_pile_input(event: InputEvent, pile: int) -> void:
	emit_signal("pile_input", event, pile)
