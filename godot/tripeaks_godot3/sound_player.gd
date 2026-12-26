extends Node

const PLACE_SOUNDS = [
	preload("res://assets/audio/card-place-1.wav"),
	preload("res://assets/audio/card-place-2.wav"),
	preload("res://assets/audio/card-place-3.wav"),
	preload("res://assets/audio/card-place-4.wav"),
]

var place_player = null


func _ready():
	place_player = AudioStreamPlayer.new()
	place_player.bus = "Master"
	add_child(place_player)


func play_place():
	if place_player == null or PLACE_SOUNDS.empty():
		return
	place_player.stream = PLACE_SOUNDS[randi() % PLACE_SOUNDS.size()]
	place_player.play()
