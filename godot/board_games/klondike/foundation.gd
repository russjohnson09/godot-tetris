@tool
extends Control
## One Klondike foundation pile: a rectangle slot with a card.tscn
## child that anchor-fits the pile rect (the board sets
## position/size, so the card is always resized to fit). Clicks
## anywhere on the pile — empty slot or top card — emit `clicked`;
## the board decides what a click means.
##
## The four piles are interchangeable display slots: the board
## decides which suit (if any) each one shows, so an empty pile
## simply renders the slot rectangle until `show_card` is called.
##
## @tool so the board's editor preview can show foundations without
## running the game; `clicked` is inert there (the board's handler
## ignores input while previewing).

signal clicked

@onready var card: TextureRect = $Card


## Show the foundation's top card (always face-up).
func show_card(info: Dictionary) -> void:
	card.setup(info)
	card.visible = true


func clear_card() -> void:
	card.visible = false


func set_highlighted(on: bool) -> void:
	card.set_highlighted(on)


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT:
			clicked.emit()
			accept_event()
