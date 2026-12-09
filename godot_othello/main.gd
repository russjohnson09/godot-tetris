extends Node2D

@onready var othello_core = $OthelloCore

func _ready() -> void:
	print("Othello Godot ready")
	print(othello_core.snapshot())
	print("Valid moves:", othello_core.get_valid_moves())
	# Test making a move
	var moves = othello_core.get_valid_moves()
	if moves.size() > 0:
		var m = moves[0]
		print("Making move at: ", m.y, m.x)
		othello_core.make_move(m.y, m.x)
		print(othello_core.snapshot())
