tool
extends TextureRect
## A single TriPeaks card: face or back.
##
## The scene carries `rect_min_size` purely as an editor
## preview size — at runtime `_ready` clears it so the card can
## shrink to fit whatever control it's placed inside. The board
## drives the actual rect: cards get position/size from the
## peak/base layout code.
##
## The board calls `setup(card_info, back_file)` with the dictionary
## from `TriPeaksCore.peak_card`/`base_card`/`waste_top`
## (`{"rank", "suit", "face_up", "svg", ...}`) and the file name to
## use when the card is face-down. Art is loaded from the shared set
## at `res://assets/cards/`.

## Tint applied to playable cards (modulate > 1 brightens).
export var highlight_color: Color = Color(1.3, 1.22, 0.72)

## Face-down texture used when `card_info.face_up` is false, e.g.
## "Back01.svg".
export var default_back: String = "Back01.svg"

var info: Dictionary = {}
var back_file: String = default_back
var highlighted := false
var selected := false
var border_parts := []

onready var badge: Label = $Badge



## Godot 3 has no font-size theme override; build a DynamicFont at the
## requested size from the theme's default family.
func _font_at_size(size: int) -> DynamicFont:
	var f := DynamicFont.new()
	f.font_data = preload("res://assets/fonts/Lato-Regular.ttf")
	f.size = size
	return f


func _ready() -> void:
	expand = true
	stretch_mode = TextureRect.STRETCH_SCALE
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	if not Engine.editor_hint:
		# Preview size only — real size comes from the parent.
		rect_min_size = Vector2.ZERO
		# Keyboard/gamepad selection border: four thin ColorRects
		# around the card edge, shown while this card is selected.
		for i in range(4):
			var part := ColorRect.new()
			part.color = Color(0.0, 0.85, 1.0, 1.0)
			part.mouse_filter = Control.MOUSE_FILTER_IGNORE
			part.visible = false
			add_child(part)
			border_parts.append(part)
		_layout_border()
	if rect_size.y > 0:
		badge.add_font_override("font", _font_at_size(int(rect_size.y * 0.16)))


func _notification(what: int) -> void:
	if what == NOTIFICATION_RESIZED:
		_layout_border()


func _layout_border() -> void:
	if border_parts.size() != 4:
		return
	var thickness := max(2, int(round(rect_size.x * 0.07)))
	border_parts[0].rect_position = Vector2.ZERO
	border_parts[1].rect_position = Vector2(0, rect_size.y - thickness)
	border_parts[2].rect_position = Vector2.ZERO
	border_parts[3].rect_position = Vector2(rect_size.x - thickness, 0)
	border_parts[0].rect_size = Vector2(rect_size.x, thickness)
	border_parts[1].rect_size = Vector2(rect_size.x, thickness)
	border_parts[2].rect_size = Vector2(thickness, rect_size.y)
	border_parts[3].rect_size = Vector2(thickness, rect_size.y)


## Configure the card's face/back and stored info, then refresh the
## texture. Safe to call before or after the node enters the tree.
func setup(card_info: Dictionary, back: String = "") -> void:
	info = card_info
	if not back.empty():
		back_file = back
	_apply_texture()


func _apply_texture() -> void:
	var file_name: String
	if bool(info.get("face_up", true)):
		file_name = str(info.get("svg", default_back))
	else:
		file_name = back_file
	texture = load("res://assets/cards/" + file_name)


## Show/hide the small corner count (used for the stock pile size).
func set_badge(text: String) -> void:
	badge.text = text
	badge.visible = not text.empty()


func set_highlighted(on: bool) -> void:
	highlighted = on
	_update_modulate()


func set_selected(on: bool) -> void:
	selected = on
	_update_modulate()


func _update_modulate() -> void:
	if selected:
		self_modulate = Color(0.78, 1.12, 1.3)
	elif highlighted:
		self_modulate = highlight_color
	else:
		self_modulate = Color.white
	for part in border_parts:
		part.visible = selected
