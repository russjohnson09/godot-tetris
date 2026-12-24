extends SceneTree
## Rasterize letter SVGs to PNG previews.
##
## Usage:
##   godot --headless --path godot/tetris -s <abs path to this script> -- <svg_dir> <png_dir> [scale]
##
## Example:
##   godot --headless --path godot/tetris \
##     -s D:/dev/godot-tetris/scripts/images/render_letter_pngs.gd -- \
##     D:/dev/godot-tetris/docs/github/assets/letters \
##     D:/dev/godot-tetris/docs/github/assets/letters

func _init() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() < 2:
		printerr("usage: render_letter_pngs.gd -- <svg_dir> <png_dir> [scale]")
		quit(1)
		return

	var svg_dir := args[0]
	var png_dir := args[1]
	var scale := 2.0
	if args.size() > 2:
		scale = args[2].to_float()

	var dir := DirAccess.open(svg_dir)
	if dir == null:
		printerr("cannot open ", svg_dir)
		quit(1)
		return

	var failed := false
	for file_name in dir.get_files():
		if not file_name.ends_with(".svg"):
			continue
		var svg_path := svg_dir.path_join(file_name)
		var f := FileAccess.open(svg_path, FileAccess.READ)
		if f == null:
			printerr("cannot open ", svg_path)
			failed = true
			continue
		var svg := f.get_as_text()
		f.close()

		var img := Image.new()
		var err := img.load_svg_from_string(svg, scale)
		if err != OK:
			printerr("svg load failed for ", file_name, ": ", err)
			failed = true
			continue

		var png_path := png_dir.path_join(file_name.get_basename() + ".png")
		var perr := img.save_png(png_path)
		if perr != OK:
			printerr("png save failed for ", file_name, ": ", perr)
			failed = true
			continue
		print("ok - ", file_name, " -> ", png_path,
			" ", img.get_width(), "x", img.get_height())

	quit(1 if failed else 0)
