extends Node
## Event-driven sound effects for checkers (scenes/sound_player.tscn).
##
## This replaces the Rust extension's deleted sound.rs: the core
## node no longer plays anything itself, it only emits
## `step_applied` (and `game_over`), and this scene plays a sound
## in reaction to the event -- a quiet knock for a step, a lower
## knock for a capture, a brighter one for a crowning.
##
## Each effect is an AudioStreamPlayer child whose `stream` is
## @export-assignable in the inspector. The defaults are the
## pre-generated knock WAVs under res://assets/audio/ written by
## tools/generate_checkers_sounds.gd (the same decaying
## partial-stack + click recipe the dropped Rust sound.rs used).
## Streams are preloaded and assigned once at _ready so events
## only ever call play() -- nothing is synthesized or loaded on
## first play.

export var step_stream: AudioStream = preload("res://.import/checkers-step.wav-550d9887957d6faf72c6d0e97c65994f.sample")
export var capture_stream: AudioStream = preload("res://.import/checkers-capture.wav-441ab85fa917a0e3283d07cf57271d6f.sample")
export var crown_stream: AudioStream = preload("res://.import/checkers-crown.wav-a916e8cec29feb46b75ef24566e5b7d3.sample")

onready var step_player: AudioStreamPlayer = $StepPlayer
onready var capture_player: AudioStreamPlayer = $CapturePlayer
onready var crown_player: AudioStreamPlayer = $CrownPlayer


func _ready() -> void:
	step_player.stream = step_stream
	capture_player.stream = capture_stream
	crown_player.stream = crown_stream


func bind_core(new_core: Node) -> void:
	new_core.connect("step_applied", self, "_on_step_applied")


func _on_step_applied(
	_from_file: int,
	_from_rank: int,
	_to_file: int,
	_to_rank: int,
	captured_file: int,
	_captured_rank: int,
	crowned: bool,
	_mover: String
) -> void:
	if crowned:
		crown_player.play()
	elif captured_file >= 0:
		capture_player.play()
	else:
		step_player.play()
