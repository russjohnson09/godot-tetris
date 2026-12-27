tool
extends Control

# Flat geometric glyphs drawn with canvas primitives so the launcher
# needs no image assets. `icon_kind` picks the glyph, `icon_color` the
# accent. Dark knockouts use KNOCKOUT, which approximates the menu
# background.

const KNOCKOUT = Color(0.05, 0.07, 0.13, 1.0)

export(String) var icon_kind = "generic" setget _set_icon_kind
export(Color) var icon_color = Color(0.92, 0.94, 0.98, 1.0) setget _set_icon_color


func _set_icon_kind(value):
	icon_kind = value
	update()


func _set_icon_color(value):
	icon_color = value
	update()


func _draw():
	var center = rect_size * 0.5
	var u = min(rect_size.x, rect_size.y) * 0.5
	match icon_kind:
		"game":
			_draw_gamepad(center, u)
		"retro":
			_draw_disc(center, u)
		"media":
			_draw_play(center, u)
		"music":
			_draw_note(center, u)
		"settings":
			_draw_sliders(center, u)
		"power":
			_draw_power(center, u)
		"info":
			_draw_info(center, u)
		_:
			draw_circle(center, u * 0.6, icon_color)


func _draw_gamepad(center, u):
	var half_h = u * 0.45
	var inset = u * 0.32
	draw_rect(Rect2(center.x - inset, center.y - half_h, inset * 2.0, half_h * 2.0), icon_color)
	draw_circle(Vector2(center.x - inset, center.y), half_h, icon_color)
	draw_circle(Vector2(center.x + inset, center.y), half_h, icon_color)
	var pad_x = center.x - u * 0.32
	var bar = u * 0.13
	var arm = u * 0.24
	draw_rect(Rect2(pad_x - bar * 0.5, center.y - arm, bar, arm * 2.0), KNOCKOUT)
	draw_rect(Rect2(pad_x - arm, center.y - bar * 0.5, arm * 2.0, bar), KNOCKOUT)
	draw_circle(Vector2(center.x + u * 0.38, center.y - u * 0.12), u * 0.11, KNOCKOUT)
	draw_circle(Vector2(center.x + u * 0.56, center.y + u * 0.12), u * 0.11, KNOCKOUT)


func _draw_disc(center, u):
	draw_circle(center, u * 0.85, icon_color)
	draw_circle(center, u * 0.58, KNOCKOUT)
	draw_circle(center, u * 0.34, icon_color)
	draw_circle(center, u * 0.14, KNOCKOUT)


func _draw_play(center, u):
	draw_arc(center, u * 0.8, 0.0, TAU, 32, icon_color, u * 0.13, true)
	var points = PoolVector2Array([
		Vector2(center.x - u * 0.25, center.y - u * 0.4),
		Vector2(center.x - u * 0.25, center.y + u * 0.4),
		Vector2(center.x + u * 0.48, center.y),
	])
	draw_colored_polygon(points, icon_color)


func _draw_note(center, u):
	draw_circle(Vector2(center.x - u * 0.18, center.y + u * 0.4), u * 0.3, icon_color)
	draw_rect(Rect2(center.x + u * 0.02, center.y - u * 0.55, u * 0.14, u * 0.95), icon_color)
	var flag = PoolVector2Array([
		Vector2(center.x + u * 0.16, center.y - u * 0.55),
		Vector2(center.x + u * 0.58, center.y - u * 0.3),
		Vector2(center.x + u * 0.16, center.y - u * 0.08),
	])
	draw_colored_polygon(flag, icon_color)


func _draw_sliders(center, u):
	var offsets = [-u * 0.42, 0.0, u * 0.42]
	var knobs = [u * 0.15, -u * 0.3, u * 0.35]
	for i in range(3):
		var x = center.x + offsets[i]
		draw_line(Vector2(x, center.y - u * 0.65), Vector2(x, center.y + u * 0.65), icon_color, u * 0.11, true)
		draw_circle(Vector2(x, center.y + knobs[i]), u * 0.18, icon_color)


func _draw_power(center, u):
	draw_arc(center, u * 0.62, deg2rad(-55.0), deg2rad(235.0), 28, icon_color, u * 0.15, true)
	draw_line(Vector2(center.x, center.y - u * 0.85), Vector2(center.x, center.y - u * 0.1), icon_color, u * 0.15, true)


func _draw_info(center, u):
	draw_arc(center, u * 0.78, 0.0, TAU, 32, icon_color, u * 0.13, true)
	draw_circle(Vector2(center.x, center.y - u * 0.32), u * 0.11, icon_color)
	draw_rect(Rect2(center.x - u * 0.08, center.y - u * 0.08, u * 0.16, u * 0.55), icon_color)
