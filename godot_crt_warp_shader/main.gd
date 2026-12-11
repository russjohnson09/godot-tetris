extends Control

func _ready() -> void:
	var rect = $CrtWarpRect
	print("initial curvature: ", rect.curvature)
	rect.curvature = 3.5
	print("updated curvature: ", rect.curvature)
	var material = rect.get_shader_material()
	print("material present: ", material != null)
	print("shader param curvature: ", material.get_shader_parameter("curvature"))
	
	var shader := load("res://crt_warp.gdshader") as Shader
	print("embedded code matches shader file: ", rect.get_shader_code() == shader.code)
	print("CRT warp demo ready")
	#get_tree().quit()
