extends Control

var frame_count: int = 0

func _ready() -> void:
	var version_info = Engine.get_version_info()
	print("pi-smoke: scene ready")
	print("pi-smoke: godot=", version_info.get("string", "unknown"))
	print("pi-smoke: os=", OS.get_name())
	print("pi-smoke: arch=", Engine.get_architecture_name())
	print("pi-smoke: display=", DisplayServer.get_name())
	print("pi-smoke: rendering_method=", RenderingServer.get_current_rendering_method())
	print("pi-smoke: rendering_driver=", RenderingServer.get_current_rendering_driver_name())
	print("pi-smoke: video_adapter=", RenderingServer.get_video_adapter_name())
	print("pi-smoke: video_adapter_vendor=", RenderingServer.get_video_adapter_vendor())
	$StatusLabel.text = "Godot is running\n%s / %s\n%s" % [
		OS.get_name(),
		Engine.get_architecture_name(),
		RenderingServer.get_video_adapter_name(),
	]

func _process(_delta: float) -> void:
	frame_count += 1
	if frame_count == 30:
		print("pi-smoke: reached frame 30")
