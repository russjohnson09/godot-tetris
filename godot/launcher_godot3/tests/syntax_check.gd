extends SceneTree

func _init():
	var main_script = load("res://main.gd")
	var tab_script = load("res://category_tab.gd")
	var item_script = load("res://menu_item.gd")
	var icon_script = load("res://xmb_icon.gd")
	if main_script != null and tab_script != null and item_script != null and icon_script != null:
		print("syntax ok")
		quit(0)
	else:
		print("syntax failed")
		quit(1)
