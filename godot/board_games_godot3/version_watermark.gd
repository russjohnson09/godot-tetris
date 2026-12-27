extends Label
## Bottom-right build/version watermark for the game-select menu.
##
## The text comes from application/config/version. CI stamps that
## project setting before export so release artifacts can be told
## apart at runtime; local editor runs keep the checked-in "dev".
## The label keeps itself out of the Android/iOS unsafe bottom/right
## edges (gesture bar, rounded corners, landscape cutout).

const WIDTH = 420.0
const HEIGHT = 52.0
const RIGHT_MARGIN = 12.0
const BOTTOM_MARGIN = 10.0
const TOUCH_FONT_SIZE = 36


func _ready() -> void:
	var version: String = str(ProjectSettings.get_setting("application/config/version"))
	if version.empty():
		version = "dev"
	text = "Build %s" % version
	if _is_touch_ui():
		var f := DynamicFont.new()
		f.font_data = preload("res://assets/fonts/Lato-Regular.ttf")
		f.size = TOUCH_FONT_SIZE
		add_font_override("font", f)
	get_viewport().connect("size_changed", self, "_apply_safe_area")
	_apply_safe_area()


## Touch UI detection: handheld OSes plus any host with a
## touchscreen get the larger watermark, mirroring the Klondike
## board's touch scaling.
func _is_touch_ui() -> bool:
	var os_name := OS.get_name()
	return os_name == "Android" or os_name == "iOS" \
		or OS.has_touchscreen_ui_hint()


func _apply_safe_area() -> void:
	var insets := [0.0, 0.0, 0.0, 0.0]
	var os_name := OS.get_name()
	if os_name == "Android" or os_name == "iOS":
		insets = _safe_area_insets()
	margin_left = -RIGHT_MARGIN - WIDTH - insets[2]
	margin_top = -BOTTOM_MARGIN - HEIGHT - insets[3]
	margin_right = -RIGHT_MARGIN - insets[2]
	margin_bottom = -BOTTOM_MARGIN - insets[3]


## Safe-area margins in canvas units, derived from the display's
## safe rect (screen px) through the viewport's final transform.
## Returns [left, top, right, bottom] (Godot 3 has no Vector4).
func _safe_area_insets() -> Array:
	var safe := Rect2(OS.get_window_safe_area())
	if safe.size.x <= 0.0 or safe.size.y <= 0.0:
		return [0.0, 0.0, 0.0, 0.0]
	var viewport_safe: Rect2 = get_viewport().get_final_transform().affine_inverse().xform(safe)
	var full := get_viewport().get_visible_rect()
	return [
		max(0.0, viewport_safe.position.x - full.position.x),
		max(0.0, viewport_safe.position.y - full.position.y),
		max(0.0, full.end.x - viewport_safe.end.x),
		max(0.0, full.end.y - viewport_safe.end.y),
	]
