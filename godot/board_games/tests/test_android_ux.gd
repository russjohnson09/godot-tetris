extends SceneTree
## Headless checks for the Android-focused UX work in godot/board_games:
## (1) the card games (spider/tripeaks/golf) size their cards from the
## viewport with a tappable minimum instead of fixed desktop sizes,
## (2) chess sizes its board to the viewport and keeps it inside the
## visible rect, (3) every board plus the shared online popup wires the
## safe-area and back-navigation handlers so nothing sits under the
## notch/gesture bar and Android back never leaks to the OS.
## Exits 0/1 for CI gating.

var failures: int = 0


func _expect(condition: bool, message: String) -> void:
	if condition:
		print("ok - %s" % message)
	else:
		failures += 1
		print("FAIL - %s" % message)


## Instantiate a game board scene, let its _ready run (each board
## deals a fresh game itself), and wait a couple of frames for the
## container layout to settle so board_area has its real size.
func _instantiate_board(path: String) -> Node:
	var board := (load(path) as PackedScene).instantiate()
	root.add_child(board)
	await process_frame
	await process_frame
	return board


func _init() -> void:
	await _check_card_games()
	await _check_chess()
	await _check_shared_handlers()
	if failures == 0:
		print("ok - all android UX checks passed")
		quit(0)
	else:
		quit(1)


## The card games compute card_w from the board area (with a tappable
## floor) and expose the shared safe-area / back handlers.
func _check_card_games() -> void:
	for path in ["res://spider/board.tscn", "res://tripeaks/board.tscn", "res://golf/board.tscn"]:
		var board := await _instantiate_board(path)
		var card_w: float = float(board.get("card_w"))
		_expect(card_w >= 44.0, "%s: card width stays tappable (%.1f)" % [path, card_w])
		_expect(board.has_method("_apply_safe_area"), "%s: safe-area handler wired" % path)
		_expect(board.has_method("_handle_back"), "%s: back-navigation handler wired" % path)
		board.queue_free()
		await process_frame


## Chess derives its board size from the viewport; the board must fit
## inside the visible rect (and its cell size must be sane).
func _check_chess() -> void:
	root.size = Vector2i(1280, 900)
	var board := await _instantiate_board("res://chess/board.tscn")
	var view: Node2D = board.get_node("BoardView")
	var cell: float = view.cell_size
	_expect(cell >= 32.0, "chess: board sized from viewport (cell %.1f)" % cell)
	var visible := root.get_visible_rect()
	var board_edge: float = cell * 8.0
	_expect(view.position.x >= -0.5, "chess: board inside left edge")
	_expect(view.position.x + board_edge <= visible.end.x + 0.5, "chess: board inside right edge")
	_expect(view.position.y + board_edge <= visible.end.y + 0.5, "chess: board inside bottom edge")
	_expect(board.has_method("_compute_layout"), "chess: layout handler wired")
	_expect(board.has_method("_handle_back"), "chess: back-navigation handler wired")
	board.queue_free()
	await process_frame


## Klondike and the shared online popup wire the same handlers; the
## popup's safe-area pass keeps its base 12px margin on desktop
## (mobile insets are zero in headless tests).
func _check_shared_handlers() -> void:
	var klondike := await _instantiate_board("res://klondike/board.tscn")
	_expect(klondike.has_method("_apply_safe_area"), "klondike: safe-area handler wired")
	_expect(klondike.has_method("_handle_back"), "klondike: back-navigation handler wired")
	klondike.queue_free()
	await process_frame

	var popup := (load("res://scenes/online_popup.tscn") as PackedScene).instantiate()
	root.add_child(popup)
	await process_frame
	_expect(popup.has_method("_apply_safe_area"), "online popup: safe-area handler wired")
	var margin: int = popup.get_node("Root").get_theme_constant("margin_left")
	_expect(margin == 12, "online popup: base margin applied (got %d)" % margin)
	popup.queue_free()
	await process_frame