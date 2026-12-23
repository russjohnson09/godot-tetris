class_name Explosion
extends Node2D
## 3-frame explosion played where an enemy died, then frees
## itself. Frames come from the mega-bot pack's explosion PNGs.

const TEX: Array[Texture2D] = [
	preload("res://assets/explosion/explosion1.png"),
	preload("res://assets/explosion/explosion2.png"),
	preload("res://assets/explosion/explosion3.png"),
]
const FRAME_TIME: float = 0.09

@onready var sprite: Sprite2D = $Sprite2D

var frame: int = 0
var frame_timer: float = 0.0


func _ready() -> void:
	sprite.texture = TEX[0]


func _process(delta: float) -> void:
	frame_timer += delta
	if frame_timer >= FRAME_TIME:
		frame_timer = 0.0
		frame += 1
		if frame >= TEX.size():
			queue_free()
			return
		sprite.texture = TEX[frame]
