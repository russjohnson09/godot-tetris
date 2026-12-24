extends Control
## Devin Chat: a minimal Android-friendly chat client for Devin's
## OpenAI-compatible inference gateway — the same backend the Devin
## CLI and the @cognitionai/opencode-devin plugin talk to.

const CHAT_COMPLETIONS_URL = "https://server.codeium.com/api/v1/chat/completions"
const DEFAULT_MODEL = "swe-2-flash"
const SECURE_STORE_ENTRY = "devin_api_key"
const SECURE_STORE_SERVICE = "devin_chat"
const SETTINGS_PATH = "user://devin_chat.cfg"
const SETTINGS_SECTION = "auth"
const SETTINGS_KEY = "api_key"

@onready var chat_display: RichTextLabel = $MarginContainer/VBoxContainer/ChatDisplay
@onready var message_input: LineEdit = $MarginContainer/VBoxContainer/InputContainer/MessageInput
@onready var send_button: Button = $MarginContainer/VBoxContainer/InputContainer/SendButton
@onready var api_key_input: LineEdit = $MarginContainer/VBoxContainer/KeyContainer/ApiKeyInput
@onready var save_key_button: Button = $MarginContainer/VBoxContainer/KeyContainer/SaveKeyButton
@onready var clear_key_button: Button = $MarginContainer/VBoxContainer/KeyContainer/ClearKeyButton
@onready var model_input: LineEdit = $MarginContainer/VBoxContainer/ModelContainer/ModelInput
@onready var status_label: Label = $MarginContainer/VBoxContainer/StatusLabel
@onready var http_request: HTTPRequest = $HTTPRequest

var api_key: String = ""
var messages: Array = []
var request_pending: bool = false
var secure_store: Node = null


func _ready() -> void:
	model_input.text = DEFAULT_MODEL
	_setup_secure_store()

	api_key = _load_persisted_api_key()
	if api_key.is_empty():
		api_key = OS.get_environment("DEVIN_API_KEY")
	_refresh_api_key_input()

	send_button.pressed.connect(_on_send_pressed)
	message_input.text_submitted.connect(func(_text): _on_send_pressed())
	save_key_button.pressed.connect(_on_save_key_pressed)
	clear_key_button.pressed.connect(_on_clear_key_pressed)
	api_key_input.text_changed.connect(func(new_text): api_key = new_text.strip_edges())
	api_key_input.text_submitted.connect(func(_text): _on_save_key_pressed())
	http_request.request_completed.connect(_on_request_completed)


## The SecurePasswordStore GDExtension (rust/secure_password_store) is
## optional: when its library is not built for the running platform the
## class is absent and the user:// ConfigFile fallback below keeps the
## key instead.
func _setup_secure_store() -> void:
	if not ClassDB.class_exists("SecurePasswordStore"):
		return
	secure_store = ClassDB.instantiate("SecurePasswordStore")
	secure_store.set("service_name", SECURE_STORE_SERVICE)
	add_child(secure_store)


func _secure_store_usable() -> bool:
	return secure_store != null and secure_store.is_supported()


func _load_persisted_api_key() -> String:
	if _secure_store_usable():
		var key: String = secure_store.get_password(SECURE_STORE_ENTRY)
		if not key.is_empty():
			return key
		# A key stored before the extension was available lives in the
		# ConfigFile; adopt it into the secure store.
		var file_key = _load_api_key_from_file()
		if not file_key.is_empty():
			secure_store.store_password(SECURE_STORE_ENTRY, file_key)
		return file_key
	return _load_api_key_from_file()


func _load_api_key_from_file() -> String:
	var cfg = ConfigFile.new()
	if cfg.load(SETTINGS_PATH) != OK:
		return ""
	return cfg.get_value(SETTINGS_SECTION, SETTINGS_KEY, "")


func _has_persisted_api_key() -> bool:
	if _secure_store_usable() and secure_store.has_password(SECURE_STORE_ENTRY):
		return true
	return _has_api_key_in_file()


func _has_api_key_in_file() -> bool:
	var cfg = ConfigFile.new()
	return cfg.load(SETTINGS_PATH) == OK and cfg.has_section_key(SETTINGS_SECTION, SETTINGS_KEY)


func _persist_api_key() -> bool:
	if api_key.is_empty():
		return false
	if _secure_store_usable():
		return secure_store.store_password(SECURE_STORE_ENTRY, api_key)
	var cfg = ConfigFile.new()
	cfg.set_value(SETTINGS_SECTION, SETTINGS_KEY, api_key)
	return cfg.save(SETTINGS_PATH) == OK


func _delete_persisted_api_key() -> void:
	if _secure_store_usable():
		secure_store.delete_password(SECURE_STORE_ENTRY)
	# Clear any file copy too, so a stale plaintext key cannot linger
	# after storage moved to the secure store.
	var cfg = ConfigFile.new()
	if cfg.load(SETTINGS_PATH) == OK and cfg.has_section(SETTINGS_SECTION):
		cfg.erase_section(SETTINGS_SECTION)
		cfg.save(SETTINGS_PATH)


## A saved key is never echoed back into the field; the placeholder
## indicates one exists, mirroring godot/openrouter_chat.
func _refresh_api_key_input() -> void:
	api_key_input.text = ""
	if _has_persisted_api_key():
		api_key_input.placeholder_text = "API key saved — type to replace"
	elif not api_key.is_empty():
		api_key_input.placeholder_text = "API key set — Save to keep"
	else:
		api_key_input.placeholder_text = "Devin API key"


func _on_save_key_pressed() -> void:
	if api_key.is_empty():
		status_label.text = "Type your Devin API key first."
		return
	if _persist_api_key():
		status_label.text = "API key saved."
	elif _secure_store_usable():
		status_label.text = "API key could not be saved: %s" % secure_store.get_last_error()
	else:
		status_label.text = "API key could not be saved."
	_refresh_api_key_input()


func _on_clear_key_pressed() -> void:
	api_key = ""
	_delete_persisted_api_key()
	_refresh_api_key_input()
	status_label.text = "API key cleared."


func _on_send_pressed() -> void:
	var text = message_input.text.strip_edges()
	if text.is_empty() or request_pending:
		return
	if api_key.is_empty():
		# The field may have been cleared while a stored key still exists.
		api_key = _load_persisted_api_key()
	if api_key.is_empty():
		status_label.text = "Enter your Devin API key first."
		return
	message_input.text = ""
	_append_message("user", text)
	_send_chat_request()


func build_request_body() -> String:
	var model = model_input.text.strip_edges()
	if model.is_empty():
		model = DEFAULT_MODEL
	return JSON.stringify({
		"model": model,
		"messages": messages,
		"stream": false,
	})


func _send_chat_request() -> void:
	var headers = PackedStringArray([
		"Content-Type: application/json",
		"Accept: application/json",
		"Authorization: Bearer " + api_key,
	])
	var err = http_request.request(
		CHAT_COMPLETIONS_URL, headers, HTTPClient.METHOD_POST, build_request_body()
	)
	if err != OK:
		status_label.text = "Could not start request (error %d)." % err
		return
	request_pending = true
	status_label.text = "Waiting for Devin..."


func _on_request_completed(result: int, response_code: int, _headers: PackedStringArray, body: PackedByteArray) -> void:
	request_pending = false
	if result != HTTPRequest.RESULT_SUCCESS:
		status_label.text = "Request failed (network error %d)." % result
		return
	var parsed = parse_response(response_code, body.get_string_from_utf8())
	if parsed["ok"]:
		_append_message("assistant", parsed["reply"])
		status_label.text = "Status: Ready"
	else:
		status_label.text = "Error: " + parsed["error"]


## Extracts the assistant reply (or an error string) from a
## /chat/completions response body.
func parse_response(response_code: int, body_text: String) -> Dictionary:
	var json = JSON.parse_string(body_text)
	if response_code < 200 or response_code >= 300:
		return {"ok": false, "error": "HTTP %d: %s" % [response_code, _error_message_from(json)]}
	if not json is Dictionary:
		return {"ok": false, "error": "Unrecognized response."}
	var choices = json.get("choices")
	if choices is Array and choices.size() > 0:
		var first = choices[0]
		if first is Dictionary:
			var message = first.get("message")
			if message is Dictionary and message.get("content") is String:
				var content: String = message["content"]
				if not content.is_empty():
					return {"ok": true, "reply": content}
	return {"ok": false, "error": "Response contained no reply."}


func _error_message_from(json) -> String:
	if json is Dictionary:
		var err = json.get("error")
		if err is Dictionary and err.get("message") is String:
			return err["message"]
		if json.get("message") is String:
			return json["message"]
	return "request failed"


func _append_message(role: String, content: String) -> void:
	messages.append({"role": role, "content": content})
	_update_chat_display()


func _update_chat_display() -> void:
	var text = ""
	for msg in messages:
		text += "[b]%s[/b]: %s\n\n" % [msg["role"].capitalize(), _escape_bbcode(msg["content"])]
	chat_display.text = text


## Replies are displayed inside a bbcode-enabled label, so any "[" they
## contain must be escaped or it would be parsed as markup.
func _escape_bbcode(value: String) -> String:
	return value.replace("[", "[lb]")
