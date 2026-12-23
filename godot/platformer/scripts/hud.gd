class_name Hud
extends Node2D
## Minimal HUD drawn in _draw: health pips, charge-shot level,
## hostiles remaining, controls hint, and center-screen messages
## for death/level-clear. Lives under a CanvasLayer (see
## main.tscn) so it renders in screen space; polls the player
## each frame.

const HP_COLOR: Color = Color(1.0, 0.45, 0.2)
const HP_EMPTY: Color = Color(0.25, 0.15, 0.1)
const CHARGE_COLOR: Color = Color(0.4, 0.8, 1.0)
const TEXT_COLOR: Color = Color(1.0, 1.0, 1.0)
const DIM_COLOR: Color = Color(1.0, 1.0, 1.0, 0.55)

var message: String = ""
var message_timer: float = 0.0


func _process(delta: float) -> void:
	message_timer = maxf(message_timer - delta, 0.0)
	queue_redraw()


func show_game_over() -> void:
	message = "GAME OVER - press R"
	message_timer = 9999.0


func show_level_clear() -> void:
	message = "LEVEL CLEAR - press R"
	message_timer = 9999.0


func _draw() -> void:
	var player = get_tree().get_first_node_in_group("player")
	if player == null:
		return
	var font: Font = ThemeDB.get_fallback_font()
	if font == null:
		return

	# Health pips, top-left
	var hp: int = player.hp
	var max_hp: int = player.max_hp
	for i in range(max_hp):
		var rect: Rect2 = Rect2(8.0 + i * 14.0, 8.0, 10.0, 10.0)
		draw_rect(rect, HP_COLOR if i < hp else HP_EMPTY)
		draw_rect(rect, Color.BLACK, false, 1.0)

	# Charge level pips under the health, only while charging
	if player.charging:
		var level: int = player._charge_level()
		for i in range(3):
			var pip: Rect2 = Rect2(8.0 + i * 10.0, 22.0, 7.0, 5.0)
			draw_rect(pip, CHARGE_COLOR if i < level else Color(1, 1, 1, 0.2))

	# Hostiles remaining, top-right
	var hostiles: int = get_tree().get_nodes_in_group("enemies").size()
	draw_string(font, Vector2(472.0, 18.0), "HOSTILES: %d" % hostiles,
		HORIZONTAL_ALIGNMENT_RIGHT, -1, 12, TEXT_COLOR)

	# Controls hint, bottom-center, small
	draw_string(font, Vector2(240.0, 262.0),
		"A/D move  SPACE jump  J shoot (hold=charge)  SHIFT dash",
		HORIZONTAL_ALIGNMENT_CENTER, -1, 10, DIM_COLOR)

	# Center message
	if message != "" and message_timer > 0.0:
		draw_string(font, Vector2(240.0, 120.0), message,
			HORIZONTAL_ALIGNMENT_CENTER, -1, 20, TEXT_COLOR)
