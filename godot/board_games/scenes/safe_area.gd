extends RefCounted
## Shared mobile-safe-area and touch-UI helpers for the board-games
## UI (klondike/board.gd, main.gd and version_watermark.gd used to
## carry their own copies of this logic; new screens should call
## these instead of re-copying it).
##
## On Android/iOS the display has unsafe regions — camera cutouts
## (notches), gesture navigation bars, rounded corners — and any
## UI placed there is obscured or untappable. `insets()` maps the
## display's safe rect (screen px) into canvas units through the
## viewport's final transform, returning left/top/right/bottom
## margins a layout can offset by. `is_touch_ui()` detects the
## hosts whose controls must be grown to finger size. On desktop
## both are inert: `insets()` returns zeros (get_display_safe_area's
## usable-rect fallback doesn't map to windowed clients) and
## `is_touch_ui()` only turns on for hosts with a touchscreen.

## Touch UI (Android/iOS): _apply_touch_ui-style passes multiply
## fonts by TOUCH_FONT_SCALE and give buttons/toggles/fields at
## least TOUCH_TAP_MIN px of height — the compact desktop controls
## are too small to hit with a finger. Same values klondike and the
## checkers HUD use.
const TOUCH_FONT_SCALE := 2.0
const TOUCH_TAP_MIN := 120.0


## Touch UI detection: handheld OSes plus any host with a
## touchscreen get the grown controls (the OS-name check mirrors
## the OS gate inside insets()).
static func is_touch_ui() -> bool:
	var os_name := OS.get_name()
	return os_name == "Android" or os_name == "iOS" \
		or DisplayServer.is_touchscreen_available()


## Safe-area margins in canvas units, derived from the display's
## safe rect (screen px) through `node`'s viewport's final
## transform. Vector4 components are left/top/right/bottom insets.
## Zero on desktop and in headless tests, where the safe rect
## doesn't map to the window.
static func insets(node: Node) -> Vector4:
	var os_name := OS.get_name()
	if os_name != "Android" and os_name != "iOS":
		return Vector4.ZERO
	var safe := Rect2(DisplayServer.get_display_safe_area())
	if safe.size.x <= 0.0 or safe.size.y <= 0.0:
		return Vector4.ZERO
	var viewport := node.get_viewport()
	if viewport == null:
		return Vector4.ZERO
	var viewport_safe := safe * viewport.get_final_transform().affine_inverse()
	var full := viewport.get_visible_rect()
	return Vector4(
		maxf(0.0, viewport_safe.position.x - full.position.x),
		maxf(0.0, viewport_safe.position.y - full.position.y),
		maxf(0.0, full.end.x - viewport_safe.end.x),
		maxf(0.0, full.end.y - viewport_safe.end.y),
	)