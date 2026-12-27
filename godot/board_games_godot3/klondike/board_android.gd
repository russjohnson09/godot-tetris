extends Control




func _ready() -> void:
	get_tree().change_scene_to(load("res://klondike/board.tscn"))
