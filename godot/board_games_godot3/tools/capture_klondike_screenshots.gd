extends Node
## Klondike screenshot capture harness (tools/capture_klondike_screenshots.tscn).
##
## This scene is a test/tooling scene, not part of the game: it
## instances the real klondike scene (res://klondike/board.tscn),
## drives its KlondikeCore node through a deterministic seeded
## sequence, waits for layout + rendering to settle, and saves the
## root viewport as PNGs. Run it via the godot-tests.yml workflow
## step (or locally) -- do not open it as the game:
##
##   xvfb-run -a -s "-screen 0 1480x1000x24" godot \
##       --rendering-driver opengl3 --audio-driver Dummy \
##       --resolution 1280x800 --path godot/board_games \
##       res://tools/capture_klondike_screenshots.tscn
##
## Screens captured, in order (fixed seed, no network):
##   01-new-game.png    -- fresh deal of seed KLONDIKE_SCREENSHOT_SEED
##                          (default 1): stock/waste, empty
##                          foundations, seven tableau piles
##   02-in-progress.png -- after three stock draws, with the waste
##                          top card picked (selection highlight)
##   03-game-over.png   -- the win overlay, reached via
##                          debug_one_move_from_win() plus the last
##                          foundation move
##
## Needs a real renderer: under --headless the dummy driver returns
## empty viewport images, so captures must run under Xvfb (or a real
## display) with opengl3 -- the same reason
## tools/capture-mobile-screenshots.sh wraps godot in xvfb-run.
##
## Configuration via environment variables (set by the workflow),
## or equivalently user args after "--" on the godot command line:
##   KLONDIKE_SCREENSHOT_SIZE=1280x800   window/viewport size in
##                                     pixels (default: the
##                                     project.godot window size)
##   KLONDIKE_SCREENSHOT_DIR=res://screenshots/klondike
##                                     output directory (res:// or
##                                     an absolute path inside the
##                                     project)
##   KLONDIKE_SCREENSHOT_SEED=1          deal seed (default 1)
## Env vars are primary because Godot may not deliver user
## args when a scene is passed positionally (see
## _parse_user_args).

const BOARD_SCENE = "res://klondike/board.tscn"
const DEFAULT_SIZE = Vector2(1280, 800)
const DEFAULT_DIR = "res://screenshots/klondike"
const DEFAULT_SEED = 1

var target_size: Vector2 = DEFAULT_SIZE
var output_dir: String = DEFAULT_DIR
var output_dir_abs: String = ""
## Path actually passed to Image.save_png(). Always a res://
## (or user://) path inside the project: save_png() to a bare
## absolute path outside the project is not reliable from a
## running game (observed on Linux: the save reported success
## but no file appeared at that OS path).
var save_dir: String = DEFAULT_DIR
var deal_seed: int = DEFAULT_SEED
var failures: int = 0


func _ready() -> void:
	_parse_user_args()
	_resolve_output_dirs()
	# Best effort: request the window size here too, so the
	# capture is the right size even if --resolution was forgotten.
	OS.window_size = target_size
	_run()


func _resolve_output_dirs() -> void:
	var project_root_abs := ProjectSettings.globalize_path("res://").trim_suffix("/")
	if output_dir.begins_with("res://") or output_dir.begins_with("user://"):
		save_dir = output_dir
	elif output_dir.is_abs_path() and output_dir.begins_with(project_root_abs + "/"):
		save_dir = "res://" + output_dir.trim_prefix(project_root_abs + "/")
	elif output_dir.is_abs_path():
		# Outside the project: try it as-is and let _capture's
		# file_exists check report honestly if it did not land.
		save_dir = output_dir
	else:
		save_dir = "res://" + output_dir
	output_dir_abs = ProjectSettings.globalize_path(save_dir) \
		if save_dir.begins_with("res://") or save_dir.begins_with("user://") \
		else save_dir


func _parse_user_args() -> void:
	# Primary mechanism: env vars (mirroring the checkers
	# CHECKERS_SCREENSHOT_* pattern). User args after "--" are
	# also accepted below, but depending on argument placement
	# Godot may not deliver them at all when a scene is given
	# positionally, so do not rely on them alone.
	var env_size := OS.get_environment("KLONDIKE_SCREENSHOT_SIZE")
	if env_size != "":
		var env_parts := env_size.split("x")
		if env_parts.size() == 2 and env_parts[0].is_valid_integer() and env_parts[1].is_valid_integer():
			target_size = Vector2(int(env_parts[0]), int(env_parts[1]))
	var env_dir := OS.get_environment("KLONDIKE_SCREENSHOT_DIR")
	if env_dir != "":
		output_dir = env_dir
	var env_seed := OS.get_environment("KLONDIKE_SCREENSHOT_SEED")
	if env_seed.is_valid_integer():
		deal_seed = int(env_seed)
	print("capture_klondike_screenshots: user_args=%s env_size=%s env_dir=%s env_seed=%s" % [
		OS.get_cmdline_user_args(),
		OS.get_environment("KLONDIKE_SCREENSHOT_SIZE"),
		OS.get_environment("KLONDIKE_SCREENSHOT_DIR"),
		OS.get_environment("KLONDIKE_SCREENSHOT_SEED")])
	for raw_arg in OS.get_cmdline_user_args():
		var arg := str(raw_arg).lstrip("-")
		if arg.begins_with("screenshot-size="):
			var parts := arg.trim_prefix("screenshot-size=").split("x")
			if parts.size() == 2 and parts[0].is_valid_integer() and parts[1].is_valid_integer():
				target_size = Vector2(int(parts[0]), int(parts[1]))
		elif arg.begins_with("screenshot-dir="):
			output_dir = arg.trim_prefix("screenshot-dir=")
		elif arg.begins_with("screenshot-seed="):
			var seed_text := arg.trim_prefix("screenshot-seed=")
			if seed_text.is_valid_integer():
				deal_seed = int(seed_text)


func _run() -> void:
	var dir := Directory.new()
	var open_err := dir.open(output_dir_abs)
	if open_err != OK or not dir.dir_exists(output_dir_abs):
		if open_err == OK:
			open_err = dir.make_dir_recursive(output_dir_abs)
	if open_err != OK:
		push_error("capture_klondike_screenshots: cannot create %s (err %d)" % [output_dir_abs, open_err])
		get_tree().quit(1)
		return

	var board: Node = (load(BOARD_SCENE) as PackedScene).instance()
	add_child(board)
	yield(_settle(), "completed")
	print("capture_klondike_screenshots: window=%s logical_viewport=%s -> %s" % [
		OS.window_size, get_viewport().get_visible_rect().size, output_dir_abs])

	var core: Node = board.get_node_or_null("KlondikeCore")
	if core == null or not ClassDB.class_exists("KlondikeCore"):
		push_error("capture_klondike_screenshots: KlondikeCore missing - build rust/klondike/klondike_godot first (see README.md).")
		get_tree().quit(1)
		return

	# 01: fresh deterministic deal (board._ready dealt seed 0;
	# redeal with the configured seed so the shot is stable even
	# if the default deal changes).
	core.new_game(deal_seed)
	yield(_settle(), "completed")
	yield(_capture("01-new-game.png"), "completed")

	# 02: a few stock draws, then pick the waste top card so the
	# shot shows the waste fan plus the selection highlight --
	# the most layout-sensitive elements after the tableau.
	for i in range(3):
		core.click_stock()
	core.pick_waste()
	yield(_settle(), "completed")
	yield(_capture("02-in-progress.png"), "completed")

	# 03: the win overlay. The debug position leaves the game one
	# foundation move from a win; playing it fires game_over,
	# which the board shows as the GameOver panel.
	core.debug_one_move_from_win()
	core.pick_tableau(0, 0)
	core.drop_on_foundation(0)
	yield(_settle(), "completed")
	yield(_capture("03-game-over.png"), "completed")

	if failures > 0:
		push_error("capture_klondike_screenshots: %d capture(s) failed" % failures)
	get_tree().quit(1 if failures > 0 else 0)


## Let layout settle and a rendered frame be available to read
## back (same reason the ggez captures encode on the next frame:
## reading the viewport in the frame a change was made in can
## return the previous frame).
func _settle(frames: int = 6) -> void:
	for i in range(frames):
		yield(get_tree(), "idle_frame")
	yield(VisualServer, "frame_post_draw")


func _capture(file_name: String) -> void:
	yield(VisualServer, "frame_post_draw")
	var image: Image = get_viewport().get_texture().get_image()
	if image == null or image.empty():
		push_error("capture_klondike_screenshots: empty viewport image for %s" % file_name)
		failures += 1
		return
	var path: String = save_dir.plus_file(file_name)
	var err := image.save_png(path)
	if err != OK or not _file_exists(path):
		push_error("capture_klondike_screenshots: save_png(%s) failed (err %d)" % [path, err])
		failures += 1
		return
	print("capture_klondike_screenshots: saved %s (%dx%d)" % [file_name, image.get_width(), image.get_height()])


func _file_exists(path: String) -> bool:
	var f := File.new()
	return f.file_exists(path)
