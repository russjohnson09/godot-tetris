@tool
extends Control
## One Klondike foundation pile: a rectangle slot showing a
## translucent greyscale ghost of the suit's ace while empty, with
## a card.tscn child that anchor-fits the pile rect (the board sets
## position/size, so the card is always resized to fit). Clicks
## anywhere on the pile — empty slot or top card — emit `clicked`;
## the board decides what a click means.
##
## @tool so the board's editor preview can show foundations without
## running the game; `clicked` is inert there (the board's handler
## ignores input while previewing).

signal clicked

const SUIT_NAMES := ["Spades", "Hearts", "Diamonds", "Clubs"]

@onready var ghost: TextureRect = $Ghost
@onready var card: TextureRect = $Card

var suit := 0


func _ready() -> void:
	_update_ghost_visibility()


## Which suit this pile holds (0=Spades, 1=Hearts, 2=Diamonds,
## 3=Clubs); drives the empty-slot ghost ace.
func setup(suit_index: int) -> void:
	suit = suit_index
	ghost.setup({"face_up": true, "svg": "Ace_of_%s.svg" % SUIT_NAMES[suit_index]})


## Show the foundation's top card (always face-up).
func show_card(info: Dictionary) -> void:
	card.setup(info)
	card.visible = true
	_update_ghost_visibility()


func clear_card() -> void:
	card.visible = false
	_update_ghost_visibility()


func set_highlighted(on: bool) -> void:
	card.set_highlighted(on)


func _update_ghost_visibility() -> void:
	ghost.visible = not card.visible


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT:
			clicked.emit()
			accept_event()
