extends TextureRect

var info = {}
var back_file = "Back01.svg"


func _ready():
	expand = true
	stretch_mode = TextureRect.STRETCH_SCALE
	mouse_filter = Control.MOUSE_FILTER_STOP


func setup(card_info, back = ""):
	info = card_info
	if back != "":
		back_file = back
	_apply_texture()


func _apply_texture():
	var file_name = back_file
	if bool(info.get("face_up", true)):
		file_name = str(info.get("svg", back_file))
	texture = load("res://assets/cards/" + file_name)


func set_highlighted(on):
	modulate = Color(1.25, 1.18, 0.65) if on else Color(1, 1, 1)
