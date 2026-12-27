extends Node
## Card sound effects for Klondike (klondike/sound_player.tscn).
##
## Plays the shared CC0 card foley set at res://assets/audio/
## (see assets/audio/README.md for provenance). `play_place()`
## picks a random card-place variant each call so repeated drops
## don't sound identical.

const PLACE_SOUNDS = [
	preload("res://.import/card-place-1.wav-fb0cdc7396b994f33b5a10f57a7477e4.sample"),
	preload("res://.import/card-place-2.wav-3d79618082cf11f8fe192e4803d88e06.sample"),
	preload("res://.import/card-place-3.wav-ac0436c06461ab863a558b80bb0ae4b4.sample"),
	preload("res://.import/card-place-4.wav-59fe2c20fb09309521b383ad6532130b.sample"),
]

onready var place_player: AudioStreamPlayer = $PlacePlayer


## Play a random card-placement sound. Safe to call from @tool
## board code: it is a no-op until the player is ready (i.e. never
## in the editor preview, where no drops happen anyway).
func play_place() -> void:
	if place_player == null:
		return
	place_player.stream = PLACE_SOUNDS[randi() % PLACE_SOUNDS.size()]
	place_player.play()
