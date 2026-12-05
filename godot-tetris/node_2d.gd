extends Node2D


@onready var tetris_core = $TetrisCore

func _ready() -> void:
	
	
	print("ready")
	print(tetris_core.snapshot())
	#add_child(TetrisCore.new())
	
	
func _process(delta: float) -> void:
	
	pass

func _on_tetris_core_on_held() -> void:
	
	pass # Replace with function body.


func _on_tetris_core_on_moved(x: int, y: int) -> void:
	print("moved")
	print(x, y)
	print(tetris_core.snapshot())

	pass # Replace with function body.
