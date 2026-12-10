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

	# The identical shader code, from the extension, for use on any node.
	print("embedded shader code length: ", rect.get_shader_code().length())

	# The same effect without the extension: load tv_static.gdshader onto a
	# plain ColorRect (bottom strip) through a ShaderMaterial.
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
	plain.material = plain_material

	print("standalone shader file intensity param: ", plain_material.get_shader_parameter("intensity"))
	print("embedded code matches shader file: ", rect.get_shader_code() == shader.code)
	print("TV static demo ready")
