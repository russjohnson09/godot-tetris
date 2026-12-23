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
## @export-assignable in the inspector (drop in any .wav/.ogg);
## when left empty a short synthesized knock is generated in
## GDScript from the exported base_hz/duration/amplitude knobs
## below, using the same decaying partial-stack + click recipe
## the dropped Rust sound.rs used (ggez app parity). Generated
## streams are cached after the first play.

@export_group("Step sound")
@export var step_stream: AudioStream
@export var step_base_hz: float = 720.0
@export var step_duration: float = 0.09
@export var step_amplitude: float = 0.55
@export_group("Capture sound")
@export var capture_stream: AudioStream
@export var capture_base_hz: float = 240.0
@export var capture_duration: float = 0.16
@export var capture_amplitude: float = 0.9
@export_group("Crown sound")
@export var crown_stream: AudioStream
@export var crown_base_hz: float = 880.0
@export var crown_duration: float = 0.18
@export var crown_amplitude: float = 0.7
@export_group("Synthesis")
@export var sample_rate: int = 44100

var _generated: Dictionary = {}
var _noise_state: int = 0
var _smoothed_noise: float = 0.0

@onready var step_player: AudioStreamPlayer = $StepPlayer
@onready var capture_player: AudioStreamPlayer = $CapturePlayer
@onready var crown_player: AudioStreamPlayer = $CrownPlayer


func _ready() -> void:
	# Pre-generate audio streams during scene initialization to eliminate
	# on-the-fly generation delay when sound effects are played during gameplay.
	_generated["step"] = _make_knock(step_base_hz, step_duration, step_amplitude)
	_generated["capture"] = _make_knock(capture_base_hz, capture_duration, capture_amplitude)
	_generated["crown"] = _make_knock(crown_base_hz, crown_duration, crown_amplitude)


func bind_core(new_core: Node) -> void:
	new_core.step_applied.connect(_on_step_applied)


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
		_play_crown()
	elif captured_file >= 0:
		_play_capture()
	else:
		_play_step()


func _play_step() -> void:
	_play(step_player, step_stream, "step", step_base_hz, step_duration, step_amplitude)


func _play_capture() -> void:
	_play(capture_player, capture_stream, "capture", capture_base_hz, capture_duration, capture_amplitude)


func _play_crown() -> void:
	_play(crown_player, crown_stream, "crown", crown_base_hz, crown_duration, crown_amplitude)


func _play(player: AudioStreamPlayer, override_stream: AudioStream, key: String, base_hz: float, duration: float, amplitude: float) -> void:
	player.stream = override_stream if override_stream != null else (_generated.get(key) ?? _generated_stream(key, base_hz, duration, amplitude))
	player.play()


func _generated_stream(key: String, base_hz: float, duration: float, amplitude: float) -> AudioStream:
	if not _generated.has(key):
		_generated[key] = _make_knock(base_hz, duration, amplitude)
	return _generated[key] as AudioStream


func _make_knock(base_hz: float, duration: float, amplitude: float) -> AudioStreamWAV:
	var stream := AudioStreamWAV.new()
	stream.format = AudioStreamWAV.FORMAT_16_BITS
	stream.mix_rate = sample_rate
	stream.stereo = false
	stream.data = _knock_pcm(base_hz, duration, amplitude)
	return stream


func _knock_pcm(base_hz: float, duration: float, amplitude: float) -> PackedByteArray:
	var num_samples := int(float(sample_rate) * duration)
	var data := PackedByteArray()
	data.resize(num_samples * 2)
	_noise_state = 0x2545F491
	_smoothed_noise = 0.0
	for i in range(num_samples):
		var sample := _knock_sample(float(i) / float(sample_rate), base_hz)
		var value := int(clampf(sample, -1.0, 1.0) * amplitude * 32767.0)
		data.encode_s16(i * 2, value)
	return data


func _knock_sample(t: float, base_hz: float) -> float:
	var decay := exp(-40.0 * t)
	var tone := 0.65 * sin(TAU * base_hz * t)
	tone += 0.25 * sin(TAU * base_hz * 2.0 * t)
	tone += 0.10 * sin(TAU * base_hz * 3.3 * t)
	_smoothed_noise = 0.6 * _smoothed_noise + 0.4 * _next_noise()
	var click := 0.45 * _smoothed_noise * exp(-300.0 * t)
	return clampf(tone * decay + click, -1.0, 1.0)


## Next deterministic noise value in [-1, 1] (xorshift32; GDScript
## ints are 64-bit, so mask back to 32 bits after each shift).
func _next_noise() -> float:
	var x := _noise_state & 0xFFFFFFFF
	x = (x ^ ((x << 13) & 0xFFFFFFFF)) & 0xFFFFFFFF
	x ^= x >> 17
	x = (x ^ ((x << 5) & 0xFFFFFFFF)) & 0xFFFFFFFF
	_noise_state = x
	return float((x >> 8) & 0xFFFFFF) / 8388608.0 - 1.0
