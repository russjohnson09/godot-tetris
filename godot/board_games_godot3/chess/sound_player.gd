extends Node
## Event-driven sound effects for chess (chess/sound_player.tscn).
##
## The Rust core node never plays anything itself — it only emits
## `move_applied` — and this scene plays a sound in reaction to
## the event: a quiet knock for a quiet move, a lower knock for a
## capture, a brighter one for a promotion or a move that gives
## check. The WAVs are the pre-generated checkers knock samples
## under res://assets/audio/ (generic decaying-partial + click
## recipe; see assets/audio/README.md).
##
## Each effect is an AudioStreamPlayer child whose `stream` is
## @export-assignable in the inspector. Streams are preloaded and
## assigned once at _ready so events only ever call play().

export var move_stream: AudioStream = preload("res://.import/checkers-step.wav-550d9887957d6faf72c6d0e97c65994f.sample")
export var capture_stream: AudioStream = preload("res://.import/checkers-capture.wav-441ab85fa917a0e3283d07cf57271d6f.sample")
export var special_stream: AudioStream = preload("res://.import/checkers-crown.wav-a916e8cec29feb46b75ef24566e5b7d3.sample")

onready var move_player: AudioStreamPlayer = $MovePlayer
onready var capture_player: AudioStreamPlayer = $CapturePlayer
onready var special_player: AudioStreamPlayer = $SpecialPlayer


func _ready() -> void:
	move_player.stream = move_stream
	capture_player.stream = capture_stream
	special_player.stream = special_stream


func bind_core(new_core: Node) -> void:
	new_core.connect("move_applied", self, "_on_move_applied")


func _on_move_applied(
	_from_file: int,
	_from_rank: int,
	_to_file: int,
	_to_rank: int,
	captured: bool,
	_castle: bool,
	promotion: bool,
	gives_check: bool,
	_mover: String
) -> void:
	if promotion or gives_check:
		special_player.play()
	elif captured:
		capture_player.play()
	else:
		move_player.play()
