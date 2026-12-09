extends Node2D

@onready var othello_core = $OthelloCore

enum AppState { START_MENU, PLAYING, GAME_OVER_SUMMARY }
enum PlayerType { HUMAN = 0, AI = 1 }

var app_state = AppState.START_MENU
var black_type = PlayerType.HUMAN
var white_type = PlayerType.HUMAN
var ai_timer = 0.0

const BOARD_SIZE = 480.0
const CELL_SIZE = 60.0 # 480 / 8 = 60

func _ready() -> void:
	print("Othello Godot ready")
	set_process(true)
	set_process_input(true)

func _process(delta: float) -> void:
	if app_state == AppState.PLAYING:
		var snapshot = othello_core.snapshot()
		if snapshot.get("game_over", false):
			app_state = AppState.GAME_OVER_SUMMARY
			queue_redraw()
			return
		
		var current_player = snapshot.get("current_player", 1) # 1: Black, 2: White
		var cur_type = black_type if current_player == 1 else white_type
		
		if cur_type == PlayerType.AI and not snapshot.get("game_over", false):
			ai_timer += delta
			if ai_timer >= 0.5:
				ai_timer = 0.0
				othello_core.ai_move()
				queue_redraw()
		else:
			ai_timer = 0.0

func _input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		match app_state:
			AppState.START_MENU:
				if event.keycode == KEY_1:
					black_type = PlayerType.AI if black_type == PlayerType.HUMAN else PlayerType.HUMAN
					queue_redraw()
				elif event.keycode == KEY_2:
					white_type = PlayerType.AI if white_type == PlayerType.HUMAN else PlayerType.HUMAN
					queue_redraw()
				elif event.keycode == KEY_ENTER or event.keycode == KEY_KP_ENTER:
					othello_core.reset()
					app_state = AppState.PLAYING
					ai_timer = 0.0
					queue_redraw()
			AppState.PLAYING:
				var snapshot = othello_core.snapshot()
				if snapshot.get("game_over", false):
					app_state = AppState.GAME_OVER_SUMMARY
					queue_redraw()
				else:
					if event.keycode == KEY_R:
						# Make random valid move
						var valid_moves = othello_core.get_valid_moves()
						if valid_moves.size() > 0:
							var m = valid_moves[randi() % valid_moves.size()]
							othello_core.make_move(m.y, m.x)
							queue_redraw()
					elif event.keycode == KEY_SPACE:
						othello_core.reset()
						ai_timer = 0.0
						queue_redraw()
					elif event.keycode == KEY_ESCAPE or event.keycode == KEY_Q:
						app_state = AppState.START_MENU
						queue_redraw()
			AppState.GAME_OVER_SUMMARY:
				if event.keycode == KEY_R:
					othello_core.reset()
					app_state = AppState.PLAYING
					ai_timer = 0.0
					queue_redraw()
				elif event.keycode == KEY_M:
					app_state = AppState.START_MENU
					queue_redraw()

	elif event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		if app_state == AppState.PLAYING:
			var snapshot = othello_core.snapshot()
			if snapshot.get("game_over", false):
				app_state = AppState.GAME_OVER_SUMMARY
				queue_redraw()
				return
			
			var current_player = snapshot.get("current_player", 1)
			var cur_type = black_type if current_player == 1 else white_type
			if cur_type == PlayerType.HUMAN:
				var viewport_size = get_viewport_rect().size
				var start_x = (viewport_size.x - BOARD_SIZE) / 2.0
				var start_y = 65.0
				var pos = event.position
				if pos.x >= start_x and pos.x < start_x + BOARD_SIZE and pos.y >= start_y and pos.y < start_y + BOARD_SIZE:
					var c = int(floor((pos.x - start_x) / CELL_SIZE))
					var r = int(floor((pos.y - start_y) / CELL_SIZE))
					if r >= 0 and r < 8 and c >= 0 and c < 8:
						if othello_core.make_move(r, c):
							queue_redraw()

func _draw() -> void:
	var viewport_size = get_viewport_rect().size
	# Background
	draw_rect(Rect2(Vector2.ZERO, viewport_size), Color(0.08, 0.35, 0.2))

	match app_state:
		AppState.START_MENU:
			draw_string(ThemeDB.fallback_font, Vector2(viewport_size.x / 2.0 - 100, 150), "OTHELLO", HORIZONTAL_ALIGNMENT_LEFT, -1, 48, Color.WHITE)
			
			var b_str = "Black: Human [1]" if black_type == PlayerType.HUMAN else "Black: AI [1]"
			var w_str = "White: Human [2]" if white_type == PlayerType.HUMAN else "White: AI [2]"
			
			draw_string(ThemeDB.fallback_font, Vector2(viewport_size.x / 2.0 - 140, 240), b_str, HORIZONTAL_ALIGNMENT_LEFT, -1, 24, Color.WHITE)
			draw_string(ThemeDB.fallback_font, Vector2(viewport_size.x / 2.0 - 140, 300), w_str, HORIZONTAL_ALIGNMENT_LEFT, -1, 24, Color.WHITE)
			draw_string(ThemeDB.fallback_font, Vector2(viewport_size.x / 2.0 - 170, 400), "Press ENTER to Start Game", HORIZONTAL_ALIGNMENT_LEFT, -1, 24, Color.WHITE)

		AppState.PLAYING, AppState.GAME_OVER_SUMMARY:
			var start_x = (viewport_size.x - BOARD_SIZE) / 2.0
			var start_y = 65.0
			
			# Board background rect
			draw_rect(Rect2(Vector2(start_x, start_y), Vector2(BOARD_SIZE, BOARD_SIZE)), Color(0.1, 0.45, 0.25))
			
			# Grid lines
			for i in range(9):
				var pos = i * CELL_SIZE
				draw_line(Vector2(start_x + pos, start_y), Vector2(start_x + pos, start_y + BOARD_SIZE), Color.BLACK, 1.5)
				draw_line(Vector2(start_x, start_y + pos), Vector2(start_x + BOARD_SIZE, start_y + pos), Color.BLACK, 1.5)
			
			var snapshot = othello_core.snapshot()
			var grid = snapshot.get("grid", PackedInt32Array())
			
			# Valid move indicators
			if not snapshot.get("game_over", false):
				var valid_moves = othello_core.get_valid_moves()
				for m in valid_moves:
					# m is Vector2i(c, r)
					var cx = start_x + m.x * CELL_SIZE + CELL_SIZE / 2.0
					var cy = start_y + m.y * CELL_SIZE + CELL_SIZE / 2.0
					draw_circle(Vector2(cx, cy), CELL_SIZE * 0.15, Color(0, 0, 0, 0.3))
			
			# Draw pieces
			for r in range(8):
				for c in range(8):
					var idx = r * 8 + c
					if idx < grid.size():
						var cell_val = grid[idx]
						if cell_val != 0:
							var cx = start_x + c * CELL_SIZE + CELL_SIZE / 2.0
							var cy = start_y + r * CELL_SIZE + CELL_SIZE / 2.0
							var piece_color = Color.BLACK if cell_val == 1 else Color.WHITE
							var border_color = Color.WHITE if cell_val == 1 else Color.BLACK
							draw_circle(Vector2(cx, cy), CELL_SIZE * 0.38, border_color)
							draw_circle(Vector2(cx, cy), CELL_SIZE * 0.35, piece_color)
			
			# Top status / score text
			var b_count = snapshot.get("black_count", 2)
			var w_count = snapshot.get("white_count", 2)
			var cur_p = snapshot.get("current_player", 1)
			var p_str = "Black" if cur_p == 1 else "White"
			var status_str = ""
			if snapshot.get("game_over", false):
				var winner = snapshot.get("winner", 0)
				if winner == 1:
					status_str = "Game Over! Black Wins! (B: %d - W: %d)" % [b_count, w_count]
				elif winner == 2:
					status_str = "Game Over! White Wins! (B: %d - W: %d)" % [b_count, w_count]
				else:
					status_str = "Game Over! It's a Draw! (B: %d - W: %d)" % [b_count, w_count]
			else:
				status_str = "Turn: %s | Black: %d  White: %d | [R]andom, [Space] Reset" % [p_str, b_count, w_count]
			
			draw_string(ThemeDB.fallback_font, Vector2(start_x, 35), status_str, HORIZONTAL_ALIGNMENT_LEFT, -1, 20, Color.WHITE)

			if app_state == AppState.GAME_OVER_SUMMARY:
				# Dark overlay
				draw_rect(Rect2(Vector2(start_x, start_y), Vector2(BOARD_SIZE, BOARD_SIZE)), Color(0, 0, 0, 0.6))
				# Summary box panel
				var box_rect = Rect2(start_x + 40, start_y + 120, BOARD_SIZE - 80, 220)
				draw_rect(box_rect, Color(0.2, 0.2, 0.2, 0.9))
				draw_rect(box_rect, Color.WHITE, false, 2.0)
				
				var sum_msg = "GAME OVER"
				var win_msg = ""
				var winner = snapshot.get("winner", 0)
				if winner == 1:
					win_msg = "Black Wins!"
				elif winner == 2:
					win_msg = "White Wins!"
				else:
					win_msg = "It's a Draw!"
				
				var score_msg = "Final Score - Black: %d | White: %d" % [b_count, w_count]
				var opt_msg = "Press [R] to Restart\nPress [M] to Return to Menu"
				
				draw_string(ThemeDB.fallback_font, Vector2(start_x + 70, start_y + 160), sum_msg, HORIZONTAL_ALIGNMENT_LEFT, -1, 28, Color.WHITE)
				draw_string(ThemeDB.fallback_font, Vector2(start_x + 70, start_y + 195), win_msg, HORIZONTAL_ALIGNMENT_LEFT, -1, 24, Color.YELLOW)
				draw_string(ThemeDB.fallback_font, Vector2(start_x + 70, start_y + 230), score_msg, HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color.WHITE)
				draw_string(ThemeDB.fallback_font, Vector2(start_x + 70, start_y + 280), opt_msg, HORIZONTAL_ALIGNMENT_LEFT, -1, 18, Color.LIGHT_GRAY)
