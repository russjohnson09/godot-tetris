extends TextureRect

var info = {}
var back_file = "Back01.svg"
var highlighted = false
var selected = false
var border_parts = []


func _ready():
	expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	stretch_mode = TextureRect.STRETCH_SCALE
	mouse_filter = Control.MOUSE_FILTER_STOP
	border_parts = [$TopBorder, $BottomBorder, $LeftBorder, $RightBorder]
	_layout_border()
	_update_modulate()


func _notification(what):
	if what == NOTIFICATION_RESIZED:
		_layout_border()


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
	highlighted = on
	_update_modulate()


func set_selected(on):
	selected = on
	_update_modulate()


func _layout_border():
	if border_parts.size() != 4:
		return
	var thickness = max(2, int(round(size.x * 0.07)))
	var width = size.x
	var height = size.y
	border_parts[0].position = Vector2.ZERO
	border_parts[0].size = Vector2(width, thickness)
	border_parts[1].position = Vector2(0, height - thickness)
	border_parts[1].size = Vector2(width, thickness)
	border_parts[2].position = Vector2.ZERO
	border_parts[2].size = Vector2(thickness, height)
	border_parts[3].position = Vector2(width - thickness, 0)
	border_parts[3].size = Vector2(thickness, height)


func _update_modulate():
	if selected:
		self_modulate = Color(0.78, 1.12, 1.3)
	elif highlighted:
		self_modulate = Color(1.25, 1.18, 0.65)
	else:
		self_modulate = Color(1, 1, 1)
	for part in border_parts:
		part.visible = selected
