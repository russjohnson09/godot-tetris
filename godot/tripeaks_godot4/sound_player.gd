extends Node

const PLACE_SOUNDS = [
	preload("res://assets/audio/card-place-1.wav"),
	preload("res://assets/audio/card-place-2.wav"),
	preload("res://assets/audio/card-place-3.wav"),
	preload("res://assets/audio/card-place-4.wav"),
]

@onready var place_player = $PlacePlayer


func play_place():
	if place_player == null or PLACE_SOUNDS.is_empty():
		return
	place_player.stream = PLACE_SOUNDS[randi() % PLACE_SOUNDS.size()]
	place_player.play()
