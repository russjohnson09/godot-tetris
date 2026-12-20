@tool
extends Control
## One Klondike foundation pile: a rectangle slot showing the suit
## letter while empty, with a card.tscn child that anchor-fits the
## pile rect (the board sets position/size, so the card is always
## resized to fit). Clicks anywhere on the pile — empty slot or top
## card — emit `clicked`; the board decides what a click means.
##
## @tool so the board's editor preview can show foundations without
## running the game; `clicked` is inert there (the board's handler
## ignores input while previewing).

signal clicked

const SUIT_LETTERS := ["S", "H", "D", "C"]

@onready var slot_label: Label = $SlotLabel
@onready var card: TextureRect = $Card

var suit := 0


func _ready() -> void:
	resized.connect(_fit_label)
	_fit_label()
	_update_label_visibility()


## Which suit this pile holds (0=Spades, 1=Hearts, 2=Diamonds,
## 3=Clubs); drives the empty-slot letter.
func setup(suit_index: int) -> void:
	suit = suit_index
	slot_label.text = SUIT_LETTERS[suit_index]


## Show the foundation's top card (always face-up).
func show_card(info: Dictionary) -> void:
	card.setup(info)
	card.visible = true
	_update_label_visibility()


func clear_card() -> void:
	card.visible = false
	_update_label_visibility()


func set_highlighted(on: bool) -> void:
	card.set_highlighted(on)


func _update_label_visibility() -> void:
	slot_label.visible = not card.visible


## Suit letter scales with pile height, matching the board's old
## placeholder sizing (40% of card height).
func _fit_label() -> void:
	if slot_label != null and size.y > 0:
		slot_label.add_theme_font_size_override("font_size", int(size.y * 0.4))


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT:
			clicked.emit()
			accept_event()
