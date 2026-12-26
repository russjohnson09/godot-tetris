@tool
extends Control
## One Klondike foundation pile: a rectangle slot with a card.tscn
## child that anchor-fits the pile rect (the board sets
## position/size, so the card is always resized to fit). Presses
## anywhere on the pile — empty slot or top card — forward the raw
## input event as `card_input`; the board decides what a press
## means (a drop target, or picking the top card back up for
## foundation retreat).
##
## The four piles are interchangeable display slots: the board
## decides which suit (if any) each one shows, so an empty pile
## simply renders the slot rectangle until `show_card` is called.
##
## @tool so the board's editor preview can show foundations without
## running the game; `card_input` is inert there (the board's
## handler ignores input while previewing).

signal card_input(event: InputEvent)

@onready var card: TextureRect = $Card


## Show the foundation's top card (always face-up).
func show_card(info: Dictionary) -> void:
	card.setup(info)
	card.visible = true


func clear_card() -> void:
	card.visible = false


func set_highlighted(on: bool) -> void:
	card.set_highlighted(on)


## The displayed card node (invisible while the pile is empty) —
## the board hides it during a drag so the ghost fan replaces it.
func top_card() -> TextureRect:
	return card


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT:
			card_input.emit(event)
			accept_event()
