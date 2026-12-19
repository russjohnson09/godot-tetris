@tool
extends TextureRect
## A single Klondike card: face or back, sized and positioned by the
## board scene, styled here so card appearance can be tweaked in one
## place (texture choice, highlight colour, badge).
##
## The script is @tool so the board's editor preview can instance
## and configure cards without running the game.
##
## The board calls `setup(card_info, back_file)` with the dictionary
## from `KlondikeCore.tableau_card`/`waste_card`/`foundation_card`
## (`{"rank", "suit", "face_up", "svg", ...}`) and the file name to
## use when the card is face-down. Art is loaded from the shared set
## at `res://assets/cards/`.

## Tint applied while the card is picked up (modulate > 1 brightens).
@export var highlight_color: Color = Color(1.3, 1.22, 0.72)

## Face-down texture used when `card_info.face_up` is false, e.g.
## "Back01.svg". The board passes a per-pile back for tableau cards.
@export var default_back: String = "Back01.svg"

## Aspect-locked minimum size for the editor preview. X and Y stay
## proportional: editing either value in the inspector rescales the
## other, and the result is mirrored to the built-in
## `custom_minimum_size` (hidden via _validate_property so these are
## the only size controls shown).
@export var min_card_width := 36.0:
	set(value):
		var aspect := _min_size_aspect()
		min_card_width = value
		if not _min_size_lock and aspect > 0.0:
			_min_size_lock = true
			min_card_height = value * aspect
			_min_size_lock = false
			_apply_min_size()

@export var min_card_height := 50.0:
	set(value):
		var aspect := _min_size_aspect()
		min_card_height = value
		if not _min_size_lock and aspect > 0.0:
			_min_size_lock = true
			min_card_width = value / aspect
			_min_size_lock = false
			_apply_min_size()

var _min_size_lock := false

## When false the board drives `size`/`custom_minimum_size`
## directly, so cards may render smaller than the preview minimum
## on narrow screens. Board-spawned cards set this before entering
## the tree.
@export var apply_min_size := true

var info: Dictionary = {}
var back_file: String = default_back

@onready var badge: Label = $Badge


func _ready() -> void:
	expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	if apply_min_size:
		_apply_min_size()
	stretch_mode = TextureRect.STRETCH_SCALE
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	if size.y > 0:
		badge.add_theme_font_size_override("font_size", int(size.y * 0.16))


func _min_size_aspect() -> float:
	return min_card_height / maxf(min_card_width, 0.001)


func _apply_min_size() -> void:
	custom_minimum_size = Vector2(min_card_width, min_card_height)


func _validate_property(property: Dictionary) -> void:
	if property.name == &"custom_minimum_size":
		property.usage = PROPERTY_USAGE_NO_EDITOR | PROPERTY_USAGE_STORAGE


## Configure the card's face/back and stored info, then refresh the
## texture. Safe to call before or after the node enters the tree.
func setup(card_info: Dictionary, back: String = "") -> void:
	info = card_info
	if not back.is_empty():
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
	badge.visible = not text.is_empty()


func set_highlighted(on: bool) -> void:
	modulate = highlight_color if on else Color.WHITE
