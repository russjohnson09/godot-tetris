extends TetrisCore



func _ready() -> void:
	
	print("start")
	var state = snapshot()
	print(state)
	
	#print(state["score"])
#
	#for cell in state["cells"]:
		#print(cell["x"], cell["y"], cell["is_falling"])

func _process(delta: float) -> void:
	
	#print("start")
	#var state = snapshot()
	#print(state)
	pass
	
	
func _on_tetris_core_on_held() -> void:
	print("held")
	pass # Replace with function body.


func _on_tetris_core_on_moved(x: int, y: int) -> void:
	print(x, y)
	
	var state = snapshot()
	print(state["score"])

	for cell in state["cells"]:
		print(cell["x"], cell["y"], cell["is_falling"])
		
	pass # Replace with function body.
