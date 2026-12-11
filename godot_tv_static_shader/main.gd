extends Control
## Demo for the Rust `TvStaticRect` node from the tv_static_shader
## GDExtension (see ../rust/tv_static_shader).
##
## Build the extension first, or Godot cannot find the `TvStaticRect`
## type and this scene's child node becomes an invisible placeholder:
##   cargo build --manifest-path rust/tv_static_shader/Cargo.toml

func _ready() -> void:
	var rect = $TvStaticRect

	# `intensity` set in main.tscn arrives through the Rust setter.
	print("initial intensity: ", rect.intensity)

	# Intensity is configurable at runtime, and clamped to 0.0..1.0.
	rect.intensity = 1.5
	print("clamped intensity: ", rect.intensity)

	var material = rect.get_shader_material()
	print("extension material present: ", material != null)
	print("extension shader intensity param: ", material.get_shader_parameter("intensity"))

	# Restore the value the scene asks for.
	rect.intensity = 0.85
	print("restored intensity: ", rect.intensity)
	print("shader param after restore: ", material.get_shader_parameter("intensity"))

	# The other static variations (see ../rust/tv_static_shader/docs):
	# 1 = blocky waves, 2 = weak-signal ghost. `mode` and the wave
	# parameters are clamped to their ranges, like `intensity`.
	rect.mode = 1
	print("blocky waves mode: ", rect.mode)
	rect.mode = 99
	print("clamped mode: ", rect.mode)
	rect.block_size = 999.0
	print("clamped block size: ", rect.block_size)
	rect.block_size = 12.0
	print("block size: ", rect.block_size)
	rect.wave_frequency = 6.0
	print("wave frequency: ", rect.wave_frequency)
	rect.wave_speed = 2.5
	print("wave speed: ", rect.wave_speed)
	rect.mode = 2
	print("weak signal mode: ", rect.mode)
	print("mode shader param: ", material.get_shader_parameter("mode"))

	# Restore the scene defaults (fine snow).
	rect.mode = 0
	rect.block_size = 8.0
	rect.wave_frequency = 4.0
	rect.wave_speed = 1.5

	# The identical shader code, from the extension, for use on any node.
	print("embedded shader code length: ", rect.get_shader_code().length())

	# The same effect without the extension: load tv_static.gdshader onto a
	# plain ColorRect (bottom strip) through a ShaderMaterial, here in the
	# weak-signal variation (mode 2) so the strip differs from the rect.
	var plain := ColorRect.new()
	plain.name = "PlainRectWithShaderFile"
	plain.color = Color(0.1, 0.05, 0.05, 1)
	add_child(plain)
	plain.set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	plain.offset_top = -80.0

	var shader := load("res://tv_static.gdshader") as Shader
	var plain_material := ShaderMaterial.new()
	plain_material.shader = shader
	plain_material.set_shader_parameter("intensity", 0.3)
	plain_material.set_shader_parameter("mode", 2)
	plain.material = plain_material

	print("standalone shader file intensity param: ", plain_material.get_shader_parameter("intensity"))
	print("standalone shader file mode param: ", plain_material.get_shader_parameter("mode"))
	print("embedded code matches shader file: ", rect.get_shader_code() == shader.code)
	print("TV static demo ready")
