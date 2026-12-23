extends SceneTree
## Headless tests for the board_games sound players: the Klondike
## and Spider play_place() variants pick a stream from the shared
## CC0 card foley set, and the checkers sound player maps
## step_applied signals to the right synthesized knock (step /
## capture / crown), caches generated streams, and produces
## deterministic PCM. Run:
##   godot --headless --audio-driver Dummy --path godot/board_games \
##     -s res://tests/test_sound_players.gd

var failures := 0


func _initialize() -> void:
	call_deferred("_run")


func _check(cond: bool, label: String) -> void:
	if cond:
		print("ok - ", label)
	else:
		failures += 1
		print("FAIL - ", label)


func _instantiate(path: String) -> Node:
	var packed := load(path) as PackedScene
	if packed == null:
		return null
	var node := packed.instantiate()
	root.add_child(node)
	return node


func _run() -> void:
	await _test_place_player("res://klondike/sound_player.tscn", "klondike")
	await _test_place_player("res://spider/sound_player.tscn", "spider")
	await _test_checkers_sound()

	if failures == 0:
		print("ok - all sound player checks passed")
		quit(0)
	else:
		print("FAIL - %d check(s) failed" % failures)
		quit(1)


func _test_place_player(path: String, label: String) -> void:
	var sp := _instantiate(path)
	_check(sp != null, "%s sound_player.tscn loads" % label)
	if sp == null:
		return
	await process_frame
	await process_frame

	sp.play_place()
	var stream = sp.place_player.stream
	_check(stream != null, "%s play_place assigns a stream" % label)
	_check(sp.place_player.playing, "%s play_place starts playback" % label)
	# Repeat calls keep picking from the preloaded variant set.
	var in_set := false
	for s in sp.PLACE_SOUNDS:
		if stream == s:
			in_set = true
	_check(in_set, "%s stream comes from PLACE_SOUNDS" % label)
	sp.queue_free()


func _test_checkers_sound() -> void:
	var sp := _instantiate("res://scenes/sound_player.tscn")
	_check(sp != null, "checkers sound_player.tscn loads")
	if sp == null:
		return
	await process_frame
	await process_frame

	# Plain step -> step player; capture -> capture player;
	# crown -> crown player.
	sp._on_step_applied(0, 0, 1, 1, -1, -1, false, "light")
	_check(sp.step_player.stream is AudioStreamWAV, "step event assigns a synthesized WAV")
	_check(sp.step_player.playing, "step event starts playback")
	_check(sp.capture_player.stream == null, "step event does not touch the capture player")

	sp._on_step_applied(0, 0, 1, 1, 2, 2, false, "dark")
	_check(sp.capture_player.stream is AudioStreamWAV, "capture event assigns a synthesized WAV")
	_check(sp.capture_player.playing, "capture event starts playback")

	sp._on_step_applied(0, 0, 1, 1, -1, -1, true, "light")
	_check(sp.crown_player.stream is AudioStreamWAV, "crown event assigns a synthesized WAV")
	_check(sp.crown_player.playing, "crown event starts playback")

	# Generated streams are cached per key.
	var a = sp._generated_stream("step", 720.0, 0.09, 0.55)
	var b = sp._generated_stream("step", 720.0, 0.09, 0.55)
	_check(a == b, "generated streams are cached")

	# Synthesis is deterministic: same knobs -> identical PCM.
	var k1: AudioStreamWAV = sp._make_knock(440.0, 0.05, 0.5)
	var k2: AudioStreamWAV = sp._make_knock(440.0, 0.05, 0.5)
	_check(k1.data.size() == int(44100.0 * 0.05) * 2, "knock PCM is 16-bit mono at sample_rate")
	_check(k1.data == k2.data, "knock synthesis is deterministic")
	_check(k1.data.size() > 0, "knock PCM is non-empty")
	sp.queue_free()
