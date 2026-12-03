extends Node2D

@export var core: TetrisCore
@export var cell_size: float = 32.0

func _process(_delta: float) -> void:
	if is_instance_valid(core):
		if Input.is_action_just_pressed("move_left"):
			core.move_by(-1, 0)
		if Input.is_action_just_pressed("move_right"):
			core.move_by(1, 0)
		if Input.is_action_just_pressed("move_down"):
			core.move_by(0, 1)
		if Input.is_action_just_pressed("rotate_clockwise"):
			core.rotate_clockwise()
		if Input.is_action_just_pressed("rotate_counterclockwise"):
			core.rotate_counterclockwise()
		if Input.is_action_just_pressed("hold_piece"):
			core.hold_piece()
	queue_redraw()


func _draw() -> void:
	if not is_instance_valid(core):
		return

	var state: Dictionary = core.snapshot()
	var cells: Array = state.get("cells", [])

	for cell in cells:
		var x := int(cell.get("x", 0))
		var y := int(cell.get("y", 0))
		var is_falling := bool(cell.get("is_falling", false))

		var color := Color.CYAN if is_falling else Color.DIM_GRAY
		var rect := Rect2(
			Vector2(x * cell_size, y * cell_size),
			Vector2(cell_size, cell_size)
		)

		draw_rect(rect, color)
		draw_rect(rect, Color.BLACK, false, 1.0)
