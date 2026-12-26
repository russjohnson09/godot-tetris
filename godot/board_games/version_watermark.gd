extends Label
## Bottom-right build/version watermark for the game-select menu.
##
## The text comes from application/config/version. CI stamps that
## project setting before export so release artifacts can be told
## apart at runtime; local editor runs keep the checked-in "dev".
## The label keeps itself out of the Android/iOS unsafe bottom/right
## edges (gesture bar, rounded corners, landscape cutout).

const SafeArea := preload("res://scenes/safe_area.gd")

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
	if SafeArea.is_touch_ui():
		add_theme_font_size_override("font_size", TOUCH_FONT_SIZE)
	get_viewport().size_changed.connect(_apply_safe_area)
	_apply_safe_area()


func _apply_safe_area() -> void:
	var insets := SafeArea.insets(self)
	offset_left = -RIGHT_MARGIN - WIDTH - insets.z
	offset_top = -BOTTOM_MARGIN - HEIGHT - insets.w
	offset_right = -RIGHT_MARGIN - insets.z
	offset_bottom = -BOTTOM_MARGIN - insets.w
