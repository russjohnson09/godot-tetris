class_name Goal
extends Area2D
## Level goal: a small flag drawn in _draw. The level connects
## body_entered to detect the player crossing it.


func _ready() -> void:
	monitoring = true


func _draw() -> void:
	# Flag pole
	draw_rect(Rect2(-1.0, -18.0, 2.0, 36.0), Color(220, 220, 220))
	draw_rect(Rect2(-1.0, -18.0, 2.0, 2.0), Color(255, 210, 60))
	# Flag cloth (two-tone checkered-ish triangle)
	var cloth: PackedVector2Array = PackedVector2Array([
		Vector2(1.0, -18.0), Vector2(13.0, -14.0), Vector2(1.0, -10.0),
	])
	draw_colored_polygon(cloth, Color(80, 220, 90))
	var notch: PackedVector2Array = PackedVector2Array([
		Vector2(13.0, -14.0), Vector2(9.0, -14.0), Vector2(13.0, -10.0),
	])
	draw_colored_polygon(notch, Color(40, 140, 60))
	# Base
	draw_rect(Rect2(-5.0, 15.0, 10.0, 3.0), Color(90, 90, 100))
