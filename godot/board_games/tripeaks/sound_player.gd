extends Node
## Card sound effects for TriPeaks (tripeaks/sound_player.tscn).
##
## Plays the shared CC0 card foley set at res://assets/audio/
## (see assets/audio/README.md for provenance). `play_place()`
## picks a random card-place variant each call so repeated moves
## don't sound identical.

const PLACE_SOUNDS: Array[AudioStream] = [
	preload("res://assets/audio/card-place-1.wav"),
	preload("res://assets/audio/card-place-2.wav"),
	preload("res://assets/audio/card-place-3.wav"),
	preload("res://assets/audio/card-place-4.wav"),
]

@onready var place_player: AudioStreamPlayer = $PlacePlayer


## Play a random card-placement sound. Safe to call from @tool
## board code: it is a no-op until the player is ready (i.e. never
## in the editor preview, where no moves happen anyway).
func play_place() -> void:
	if place_player == null:
		return
	place_player.stream = PLACE_SOUNDS[randi() % PLACE_SOUNDS.size()]
	place_player.play()
