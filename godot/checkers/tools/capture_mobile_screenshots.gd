extends Node
## Mobile-size screenshot capture harness (tools/capture_mobile_screenshots.tscn).
##
## This scene is a test/tooling scene, not part of the game: it
## instances the real main scene (res://main.tscn), drives it to
## each screen through the same CheckersCore funcs the UI uses
## (start_local_game / click_square / return_to_menu, plus showing
## the online popup), waits for layout + rendering to settle, and
## saves the root viewport as PNGs. Run it via
## tools/capture-mobile-screenshots.sh (see README.md,
## "Mobile screenshots") -- do not open it as the game.
##
## Why a separate harness scene instead of capture code in
## main.gd: the ggez apps carry their GGEZ_SCREENSHOT mode inside
## the game (see build-scripts/capture-ggez-screenshots.sh), but
## here the capture-only driving can live entirely outside the
## shipped scenes, so normal play (and the Android export, which
## exports main.tscn) is untouched.
##
## Screens captured, in order:
##   01-start-menu.png            -- initial menu state
##   02-local-game.png            -- local game after Light's opening
##                                   move (last-move highlight on the
##                                   from/to squares) with a Dark
##                                   piece selected (selection ring +
##                                   destination dots)
##   03-online-popup.png          -- online popup, scrolled to top
##   04-online-popup-sign-in.png  -- popup scrolled to the bottom
##                                   (email/password/sign-in fields);
##                                   skipped when the form fits
##                                   without scrolling (tall portrait
##                                   sizes), where it would be a
##                                   byte-identical duplicate of 03
##   05-online-popup-sign-up.png  -- same, in sign-up mode (the
##                                   confirm-password field reachable)
##
## The online popup is shown by setting it visible (and telling
## the core via set_popup_open) rather than through
## request_open_online_popup()/show_popup(), which would call
## refresh_hosted_games() and query Firebase/Firestore. The
## screenshots must be deterministic and work offline, so no
## network request is made and the hosted-games list is empty.
##
## Configuration via environment variables (set by
## tools/capture-mobile-screenshots.sh, mirroring the ggez
## GGEZ_SCREENSHOT pattern), or equivalently user args after
## "--" on the godot command line:
##   CHECKERS_SCREENSHOT_SIZE=1080x2400   window/viewport size
##                                 in pixels (default 1080x2400,
##                                 a 20:9 phone)
##   CHECKERS_SCREENSHOT_DIR=res://screenshots/mobile-1080x2400
##                                 output directory (res:// or an
##                                 absolute path; default as shown)
## Env vars are primary because Godot may not deliver user
## args when a scene is passed positionally (see
## _parse_user_args).

const MAIN_SCENE := "res://main.tscn"
const DEFAULT_SIZE := Vector2i(1080, 2400)
const DEFAULT_DIR := "res://screenshots/mobile-1080x2400"

var target_size: Vector2i = DEFAULT_SIZE
var output_dir: String = DEFAULT_DIR
var output_dir_abs: String = ""
## Path actually passed to Image.save_png(). Always a res://
## (or user://) path inside the project: save_png() to a bare
## absolute path outside the project is not reliable from a
## running game (observed on Linux: the save reported success
## but no file appeared at that OS path).
var save_dir: String = DEFAULT_DIR
var failures: int = 0


func _ready() -> void:
	_parse_user_args()
	_resolve_output_dirs()
	# Best effort: request the mobile window size here too, so the
	# capture is the right size even if --resolution was forgotten.
	# The shell wrapper also passes --resolution and sizes Xvfb.
	get_window().size = target_size
	_run()


func _resolve_output_dirs() -> void:
	var project_root_abs := ProjectSettings.globalize_path("res://").trim_suffix("/")
	if output_dir.begins_with("res://") or output_dir.begins_with("user://"):
		save_dir = output_dir
	elif output_dir.is_absolute_path() and output_dir.begins_with(project_root_abs + "/"):
		save_dir = "res://" + output_dir.trim_prefix(project_root_abs + "/")
	elif output_dir.is_absolute_path():
		# Outside the project: try it as-is and let _capture's
		# file_exists check report honestly if it did not land.
		save_dir = output_dir
	else:
		save_dir = "res://" + output_dir
	output_dir_abs = ProjectSettings.globalize_path(save_dir) \
		if save_dir.begins_with("res://") or save_dir.begins_with("user://") \
		else save_dir


func _parse_user_args() -> void:
	# Primary mechanism (set by capture-mobile-screenshots.sh,
	# mirroring the ggez GGEZ_SCREENSHOT env pattern): env vars.
	# User args after "--" are also accepted below, but depending
	# on argument placement Godot may not deliver them at all
	# when a scene is given positionally (observed: user_args
	# came back empty), so do not rely on them alone.
	var env_size := OS.get_environment("CHECKERS_SCREENSHOT_SIZE")
	if env_size != "":
		var env_parts := env_size.split("x")
		if env_parts.size() == 2 and env_parts[0].is_valid_int() and env_parts[1].is_valid_int():
			target_size = Vector2i(int(env_parts[0]), int(env_parts[1]))
	var env_dir := OS.get_environment("CHECKERS_SCREENSHOT_DIR")
	if env_dir != "":
		output_dir = env_dir
	# Godot does not reliably keep the leading "--" on user args
	# (OS.get_cmdline_user_args() may return them stripped), so
	# match with or without it.
	print("capture_mobile_screenshots: user_args=%s cmdline_args=%s env_size=%s env_dir=%s" % [
		OS.get_cmdline_user_args(), OS.get_cmdline_args(),
		OS.get_environment("CHECKERS_SCREENSHOT_SIZE"), OS.get_environment("CHECKERS_SCREENSHOT_DIR")])
	for raw_arg in OS.get_cmdline_user_args():
		var arg := String(raw_arg).lstrip("-")
		if arg.begins_with("screenshot-size="):
			var parts := arg.trim_prefix("screenshot-size=").split("x")
			if parts.size() == 2 and parts[0].is_valid_int() and parts[1].is_valid_int():
				target_size = Vector2i(int(parts[0]), int(parts[1]))
		elif arg.begins_with("screenshot-dir="):
			output_dir = arg.trim_prefix("screenshot-dir=")


func _run() -> void:
	var err := DirAccess.make_dir_recursive_absolute(output_dir_abs)
	if err != OK:
		push_error("capture_mobile_screenshots: cannot create %s (err %d)" % [output_dir_abs, err])
		get_tree().quit(1)
		return

	var main: Node = (load(MAIN_SCENE) as PackedScene).instantiate()
	add_child(main)
	await _settle()
	print("capture_mobile_screenshots: window=%s logical_viewport=%s -> %s" % [
		get_window().size, get_viewport().get_visible_rect().size, output_dir_abs])

	var core: Node = main.get_node("CheckersCore")
	if core == null or not ClassDB.class_exists("CheckersCore"):
		push_error("capture_mobile_screenshots: CheckersCore missing - build rust/checkers/checkers_godot first (see README.md).")
		get_tree().quit(1)
		return

	# 01: start menu (the initial state _ready settles into).
	await _capture("01-start-menu.png")

	# 02: local game after Light's opening move, with a Dark piece
	# then selected, so the shot shows the board, pieces, HUD,
	# the last-move highlight on Light's from/to squares and the
	# selection/destination highlights -- the most
	# layout-sensitive screen.
	core.call("start_local_game")
	await _settle()
	_make_opening_move(core)
	await _settle()
	_select_piece_with_destinations(core, [3, 4])
	await _settle()
	await _capture("02-local-game.png")

	# Back to the menu, then 03-05: the online popup (top,
	# sign-in bottom, sign-up bottom). See the header comment
	# for why it is shown directly instead of via show_popup().
	core.call("return_to_menu")
	await _settle()
	var popup: Node = main.get_node("OnlinePopup")
	var scroll: ScrollContainer = popup.get_node("Root/Panel/Margin/VBox/Scroll") as ScrollContainer
	popup.set("visible", true)
	core.call("set_popup_open", true)
	# Pin the autogenerated game name to a fixed value: it is
	# random per run (adjective + noun), and a name that
	# changes on every regeneration would make every later
	# screenshot diff noisy for no layout reason.
	var game_name_edit: LineEdit = popup.get_node("Root/Panel/Margin/VBox/Scroll/FormVBox/GameNameRow/GameNameEdit") as LineEdit
	game_name_edit.text = "Brave Harbor"
	scroll.scroll_vertical = 0
	await _settle()
	await _capture("03-online-popup.png")

	scroll.scroll_vertical = 999999
	await _settle()
	if scroll.scroll_vertical == 0:
		# The whole form fits at this window size (e.g. tall
		# portrait): a "scrolled to the bottom" shot would be
		# identical to 03, so skip it instead of saving a dup.
		print("capture_mobile_screenshots: form fits without scrolling at %s; skipping 04-online-popup-sign-in.png" % target_size)
	else:
		await _capture("04-online-popup-sign-in.png")

	var auth_mode: OptionButton = popup.get_node("Root/Panel/Margin/VBox/Scroll/FormVBox/AuthModeOption") as OptionButton
	auth_mode.select(1)
	auth_mode.item_selected.emit(1)
	await _settle()
	scroll.scroll_vertical = 999999
	await _settle()
	await _capture("05-online-popup-sign-up.png")

	if failures > 0:
		push_error("capture_mobile_screenshots: %d capture(s) failed" % failures)
	get_tree().quit(1 if failures > 0 else 0)


## Click the first piece whose code is in `codes` (1/2 = light,
## 3/4 = dark, logical order) that has a legal destination,
## mirroring a player tapping it.
func _select_piece_with_destinations(core: Node, codes: Array) -> void:
	for file in range(8):
		for rank in range(8):
			var code: int = int(core.call("get_piece_code", file, rank))
			if code in codes:
				core.call("click_square", file, rank)
				if int(core.call("get_destination_count")) > 0:
					return


## Play Light's first legal opening move through the core's own
## click path (select a light piece, then click its first
## destination), so the board has a last move to highlight.
func _make_opening_move(core: Node) -> void:
	_select_piece_with_destinations(core, [1, 2])
	if int(core.call("get_destination_count")) == 0:
		return
	var dest: Dictionary = core.call("get_destination", 0)
	core.call("click_square", int(dest.get("file", -1)), int(dest.get("rank", -1)))


## Let layout settle and a rendered frame be available to read
## back (same reason the ggez captures encode on the next frame:
## reading the viewport in the frame a change was made in can
## return the previous frame).
func _settle(frames: int = 6) -> void:
	for i in range(frames):
		await get_tree().process_frame
	await RenderingServer.frame_post_draw


func _capture(file_name: String) -> void:
	await RenderingServer.frame_post_draw
	var image: Image = get_viewport().get_texture().get_image()
	if image == null or image.is_empty():
		push_error("capture_mobile_screenshots: empty viewport image for %s" % file_name)
		failures += 1
		return
	var path := save_dir.path_join(file_name)
	var err := image.save_png(path)
	if err != OK or not FileAccess.file_exists(path):
		push_error("capture_mobile_screenshots: save_png(%s) failed (err %d)" % [path, err])
		failures += 1
		return
	print("capture_mobile_screenshots: saved %s (%dx%d)" % [file_name, image.get_width(), image.get_height()])
