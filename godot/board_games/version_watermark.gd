extends Label
## Bottom-right build/version watermark for the game-select menu.
##
## The text comes from application/config/version. CI stamps that
## project setting before export so release artifacts can be told
## apart at runtime; local editor runs keep the checked-in "dev".
## The label keeps itself out of the Android/iOS unsafe bottom/right
## edges (gesture bar, rounded corners, landscape cutout).

const WIDTH := 420.0
const HEIGHT := 52.0
const RIGHT_MARGIN := 12.0
const BOTTOM_MARGIN := 10.0
const TOUCH_FONT_SIZE := 36


func _ready() -> void:
	var version: String = String(ProjectSettings.get_setting("application/config/version", "dev"))
	if version.is_empty():
		version = "dev"
	text = "Build %s" % version
	if _is_touch_ui():
		add_theme_font_size_override("font_size", TOUCH_FONT_SIZE)
	get_viewport().size_changed.connect(_apply_safe_area)
	_apply_safe_area()


## Touch UI detection: handheld OSes plus any host with a
## touchscreen get the larger watermark, mirroring the Klondike
## board's touch scaling.
func _is_touch_ui() -> bool:
	var os_name := OS.get_name()
	return os_name == "Android" or os_name == "iOS" \
		or DisplayServer.is_touchscreen_available()


func _apply_safe_area() -> void:
	var insets := Vector4.ZERO
	var os_name := OS.get_name()
	if os_name == "Android" or os_name == "iOS":
		insets = _safe_area_insets()
	offset_left = -RIGHT_MARGIN - WIDTH - insets.z
	offset_top = -BOTTOM_MARGIN - HEIGHT - insets.w
	offset_right = -RIGHT_MARGIN - insets.z
	offset_bottom = -BOTTOM_MARGIN - insets.w


## Safe-area margins in canvas units, derived from the display's
## safe rect (screen px) through the viewport's final transform.
func _safe_area_insets() -> Vector4:
	var safe := Rect2(DisplayServer.get_display_safe_area())
	if safe.size.x <= 0.0 or safe.size.y <= 0.0:
		return Vector4.ZERO
	var viewport_safe := safe * get_viewport().get_final_transform().affine_inverse()
	var full := get_viewport().get_visible_rect()
	return Vector4(
		maxf(0.0, viewport_safe.position.x - full.position.x),
		maxf(0.0, viewport_safe.position.y - full.position.y),
		maxf(0.0, full.end.x - viewport_safe.end.x),
		maxf(0.0, full.end.y - viewport_safe.end.y),
	)
