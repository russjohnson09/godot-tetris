extends Control

# Displays the current OS details on screen: distro, kernel, CPU, GPU,
# renderer, screen, locale and clock. Pure GDScript, no GDNative.

const CLOCK_REFRESH_SECONDS = 1.0

onready var details_label: Label = $Details

# Text most recently written to the label, kept in sync so tests can
# compare against it without racing the "Now" clock line.
var details_text = ""

var _elapsed_since_clock_refresh = 0.0


func _ready():
	# The Pi display service boots straight into this app fullscreen on
	# an X console with no pointer attached; OS.get_name() is "X11"
	# there, so hide the cursor at startup (other OSes keep theirs).
	if OS.get_name() == "X11":
		Input.set_mouse_mode(Input.MOUSE_MODE_HIDDEN)
	_refresh_details()


func _process(delta):
	_elapsed_since_clock_refresh += delta
	if _elapsed_since_clock_refresh >= CLOCK_REFRESH_SECONDS:
		_elapsed_since_clock_refresh = 0.0
		_refresh_details()


func _refresh_details():
	details_text = build_details_text()
	details_label.text = details_text


# Full multi-line text shown in the details label. Each line is a
# "Key: value" pair produced by collect_details().
func build_details_text() -> String:
	var lines = []
	for entry in collect_details():
		lines.append("%s: %s" % [entry["key"], entry["value"]])
	return PoolStringArray(lines).join("\n")


# Collects one "key: value" dictionary per OS detail line.
func collect_details() -> Array:
	var details = []
	details.append(_entry("OS", "%s (%s)" % [OS.get_name(), _distro_name()]))
	details.append(_entry("Kernel", _kernel_string()))
	details.append(_entry("Hostname", _hostname()))
	details.append(_entry("Engine", Engine.get_version_info()["string"]))
	details.append(_entry("Renderer", _renderer_name()))
	details.append(_entry("GPU", _gpu_string()))
	details.append(_entry("CPU", _cpu_name()))
	details.append(_entry("Cores", str(OS.get_processor_count())))
	details.append(_entry("Screen", _screen_string()))
	details.append(_entry("Locale", "%s (%s)" % [OS.get_locale(), OS.get_locale_language()]))
	details.append(_entry("User data", OS.get_user_data_dir()))
	details.append(_entry("Time zone", OS.get_time_zone_info()["name"]))
	details.append(_entry("Now", _now_string()))
	return details


func _entry(key: String, value: String) -> Dictionary:
	return {"key": key, "value": value}


# Debian-style PRETTY_NAME from /etc/os-release on Linux; falls back to
# OS.get_version() when the file is missing or we are not on X11.
func _distro_name() -> String:
	if OS.get_name() != "X11":
		return OS.get_version()
	var release_file = File.new()
	if release_file.open("/etc/os-release", File.READ) != OK:
		return OS.get_version()
	var pretty_name = ""
	while not release_file.eof_reached():
		var line = release_file.get_line()
		if line.begins_with("PRETTY_NAME="):
			pretty_name = line.substr("PRETTY_NAME=".length()).strip_edges()
			pretty_name = pretty_name.trim_prefix('"').trim_suffix('"')
			break
	release_file.close()
	if pretty_name.empty():
		return OS.get_version()
	return pretty_name


# "Kernel release arch" from uname on Linux; falls back to OS.get_version().
func _kernel_string() -> String:
	if OS.get_name() != "X11":
		return OS.get_version()
	var output = []
	var exit_code = OS.execute("uname", ["-srm"], true, output)
	if exit_code != 0 or output.empty():
		return OS.get_version()
	return str(output[0]).strip_edges()


func _hostname() -> String:
	var env_hostname = OS.get_environment("HOSTNAME")
	if not env_hostname.empty():
		return env_hostname
	var output = []
	var exit_code = OS.execute("uname", ["-n"], true, output)
	if exit_code == 0 and not output.empty():
		return str(output[0]).strip_edges()
	return "unknown"


# The video driver in use ("GLES2"/"GLES3") plus its index.
func _renderer_name() -> String:
	var driver_index = OS.get_current_video_driver()
	return "%s (index %d)" % [OS.get_video_driver_name(driver_index), driver_index]


func _gpu_string() -> String:
	return "%s / %s" % [
		VisualServer.get_video_adapter_name(),
		VisualServer.get_video_adapter_vendor(),
	]


# On X11, OS.get_processor_name() logs an engine error and returns "" on
# machines whose /proc/cpuinfo lacks a "model name" line (e.g. ARM), so
# parse the file directly. Other platforms expose the real name via the
# OS API.
func _cpu_name() -> String:
	if OS.get_name() == "X11":
		return _cpu_model_from_proc_cpuinfo()
	return OS.get_processor_name()


func _cpu_model_from_proc_cpuinfo() -> String:
	var cpuinfo = File.new()
	if cpuinfo.open("/proc/cpuinfo", File.READ) != OK:
		return "unknown"
	var model = ""
	while not cpuinfo.eof_reached():
		var line = cpuinfo.get_line()
		if line.begins_with("model name") or line.begins_with("Model"):
			model = line.split(":", true, 1)[1].strip_edges()
			break
	cpuinfo.close()
	if model.empty():
		return "unknown"
	return model


func _screen_string() -> String:
	var size = OS.get_screen_size()
	var refresh_rate = OS.get_screen_refresh_rate()
	if is_nan(refresh_rate):
		return "%dx%d at %d DPI" % [int(size.x), int(size.y), OS.get_screen_dpi()]
	return "%dx%d at %d DPI, %.1f Hz" % [
		int(size.x), int(size.y), OS.get_screen_dpi(), refresh_rate,
	]


func _now_string() -> String:
	var date_time = OS.get_datetime()
	return "%04d-%02d-%02d %02d:%02d:%02d" % [
		date_time["year"], date_time["month"], date_time["day"],
		date_time["hour"], date_time["minute"], date_time["second"],
	]