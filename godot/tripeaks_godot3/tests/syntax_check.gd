extends SceneTree

func _init():
	var main_script = load("res://main.gd")
	var card_script = load("res://card.gd")
	if main_script != null and card_script != null:
		print("syntax ok")
		quit(0)
	else:
		print("syntax failed")
		quit(1)
