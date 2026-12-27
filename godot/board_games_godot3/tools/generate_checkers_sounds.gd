extends SceneTree
## Generates the checkers knock WAVs committed under
## res://assets/audio/ (checkers-step.wav, checkers-capture.wav,
## checkers-crown.wav).
##
## scenes/sound_player.gd used to synthesize these knocks in
## GDScript on first play (caching the stream afterwards); the
## synthesis blocked the audio thread long enough that the first
## step/capture/crown of a session was audibly late. The same
## decaying partial-stack + click recipe -- the one the dropped
## Rust sound.rs used -- now lives here as an offline generator:
## the game only ever plays pre-generated, preloaded WAV files.
##
## Re-run after changing a knob below, then commit the WAVs:
##
##   godot --headless --path godot/board_games \
##     -s res://tools/generate_checkers_sounds.gd

const SAMPLE_RATE: int = 44100

## path -> [base_hz, duration_seconds, amplitude]. The step is a
## quiet knock, the capture a lower/heavier one, the crown a
## brighter one -- matching the ggez app's feedback.
const KNOCKS: Dictionary = {
	"res://assets/audio/checkers-step.wav": [720.0, 0.09, 0.55],
	"res://assets/audio/checkers-capture.wav": [240.0, 0.16, 0.9],
	"res://assets/audio/checkers-crown.wav": [880.0, 0.18, 0.7],
}

var _noise_state: int = 0
var _smoothed_noise: float = 0.0


func _initialize() -> void:
	var failures: int = 0
	for path in KNOCKS:
		var knobs: Array = KNOCKS[path]
		var stream := _make_knock(knobs[0], knobs[1], knobs[2])
		var err := stream.save_to_wav(path)
		if err == OK:
			print("ok - wrote %s (%d bytes PCM)" % [path, stream.data.size()])
		else:
			failures += 1
			print("FAIL - %s (err %d)" % [path, err])
	quit(1 if failures > 0 else 0)


func _make_knock(base_hz: float, duration: float, amplitude: float) -> AudioStreamSample:
	var stream := AudioStreamSample.new()
	stream.format = AudioStreamSample.FORMAT_16_BITS
	stream.mix_rate = SAMPLE_RATE
	stream.stereo = false
	stream.data = _knock_pcm(base_hz, duration, amplitude)
	return stream


func _knock_pcm(base_hz: float, duration: float, amplitude: float) -> PoolByteArray:
	var num_samples := int(float(SAMPLE_RATE) * duration)
	var data := PoolByteArray()
	data.resize(num_samples * 2)
	_noise_state = 0x2545F491
	_smoothed_noise = 0.0
	for i in range(num_samples):
		var sample := _knock_sample(float(i) / float(SAMPLE_RATE), base_hz)
		var value := int(clamp(sample, -1.0, 1.0) * amplitude * 32767.0)
		var u := value & 0xFFFF
		data[i * 2] = u & 0xFF
		data[i * 2 + 1] = (u >> 8) & 0xFF
	return data


func _knock_sample(t: float, base_hz: float) -> float:
	var decay := exp(-40.0 * t)
	var tone := 0.65 * sin(TAU * base_hz * t)
	tone += 0.25 * sin(TAU * base_hz * 2.0 * t)
	tone += 0.10 * sin(TAU * base_hz * 3.3 * t)
	_smoothed_noise = 0.6 * _smoothed_noise + 0.4 * _next_noise()
	var click := 0.45 * _smoothed_noise * exp(-300.0 * t)
	return clamp(tone * decay + click, -1.0, 1.0)


## Next deterministic noise value in [-1, 1] (xorshift32; GDScript
## ints are 64-bit, so mask back to 32 bits after each shift).
func _next_noise() -> float:
	var x := _noise_state & 0xFFFFFFFF
	x = (x ^ ((x << 13) & 0xFFFFFFFF)) & 0xFFFFFFFF
	x ^= x >> 17
	x = (x ^ ((x << 5) & 0xFFFFFFFF)) & 0xFFFFFFFF
	_noise_state = x
	return float((x >> 8) & 0xFFFFFF) / 8388608.0 - 1.0
