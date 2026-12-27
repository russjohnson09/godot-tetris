extends SceneTree
## Headless tests for the board_games sound players: the Klondike,
## Spider, TriPeaks and Golf play_place() variants pick a stream from the shared
## CC0 card foley set, and the checkers sound player assigns its
## pre-generated knock WAVs at _ready and maps step_applied
## signals to the right player (step / capture / crown). Run:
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
	var node := packed.instance()
	root.add_child(node)
	return node


func _run() -> void:
	yield(_test_place_player("res://klondike/sound_player.tscn", "klondike"), "completed")
	yield(_test_place_player("res://spider/sound_player.tscn", "spider"), "completed")
	yield(_test_place_player("res://tripeaks/sound_player.tscn", "tripeaks"), "completed")
	yield(_test_place_player("res://golf/sound_player.tscn", "golf"), "completed")
	yield(_test_checkers_sound(), "completed")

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
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	sp.play_place()
	var stream = sp.place_player.stream
	_check(stream != null, "%s play_place assigns a stream" % label)
	_check(stream is AudioStreamSample, "%s stream is a pre-generated WAV" % label)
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
	yield(self, "idle_frame")
	yield(self, "idle_frame")

	# Streams are the pre-generated WAVs assigned once at _ready.
	_check(sp.step_player.stream == sp.step_stream, "step player has the step WAV")
	_check(sp.capture_player.stream == sp.capture_stream, "capture player has the capture WAV")
	_check(sp.crown_player.stream == sp.crown_stream, "crown player has the crown WAV")
	_check(sp.step_player.stream is AudioStreamSample, "step stream is a pre-generated WAV")
	_check(sp.capture_player.stream is AudioStreamSample, "capture stream is a pre-generated WAV")
	_check(sp.crown_player.stream is AudioStreamSample, "crown stream is a pre-generated WAV")
	var step_wav := sp.step_player.stream as AudioStreamSample
	_check(step_wav != null and step_wav.data.size() > 0, "step WAV PCM is non-empty")

	# Plain step -> step player; capture -> capture player;
	# crown -> crown player.
	sp._on_step_applied(0, 0, 1, 1, -1, -1, false, "light")
	_check(sp.step_player.playing, "step event starts playback")
	_check(not sp.capture_player.playing, "step event does not touch the capture player")

	sp._on_step_applied(0, 0, 1, 1, 2, 2, false, "dark")
	_check(sp.capture_player.playing, "capture event starts playback")

	sp._on_step_applied(0, 0, 1, 1, -1, -1, true, "light")
	_check(sp.crown_player.playing, "crown event starts playback")
	sp.queue_free()
