tool
extends TextureRect
## A single Klondike card: face or back.
##
## The scene carries `rect_min_size` purely as an editor
## preview size — at runtime `_ready` clears it so the card can
## shrink to fit whatever control it's placed inside (foundation
## piles, board slots). Parents drive the actual rect: board cards
## get position/size from the layout code; pile children use
## full-rect anchors.
##
## The board calls `setup(card_info, back_file)` with the dictionary
## from `KlondikeCore.tableau_card`/`waste_card`/`foundation_card`
## (`{"rank", "suit", "face_up", "svg", ...}`) and the file name to
## use when the card is face-down. Art is loaded from the shared set
## at `res://assets/cards/`.

## Tint applied while the card is picked up (modulate > 1 brightens).
export var highlight_color: Color = Color(1.3, 1.22, 0.72)

## Face-down texture used when `card_info.face_up` is false, e.g.
## "Back01.svg". All face-down cards share one back — the board's
## Settings "Card back" option chooses which.
export var default_back: String = "Back01.svg"

var info: Dictionary = {}
var back_file: String = default_back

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
	if rect_size.y > 0:
		badge.add_font_override("font", _font_at_size(int(rect_size.y * 0.16)))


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
	modulate = highlight_color if on else Color.white
