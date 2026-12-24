extends SceneTree
## Headless checks for Devin Chat. Run (after a one-time import):
##
##   godot --headless --path godot/devin_chat --import
##   godot --headless --path godot/devin_chat -s res://tests/test_devin_chat.gd
##
## Exits 0 when every check passes, 1 otherwise.

var _failures := 0


func _init() -> void:
	_run.call_deferred()


func _run() -> void:
	await _check_main_scene()
	if _failures == 0:
		print("PASS: all Devin Chat checks passed")
		quit(0)
	else:
		push_error("FAIL: %d Devin Chat check(s) failed" % _failures)
		quit(1)


func _expect(condition: bool, message: String) -> void:
	if condition:
		print("ok - ", message)
	else:
		_failures += 1
		push_error("FAIL - " + message)


func _check_main_scene() -> void:
	var packed: PackedScene = load("res://main.tscn")
	_expect(packed != null, "main.tscn loads")
	if packed == null:
		return
	var main = packed.instantiate()
	root.add_child(main)
	await process_frame # let _ready() wire up the @onready nodes

	var model_input: LineEdit = main.get_node("MarginContainer/VBoxContainer/ModelContainer/ModelInput")
	var api_key_input: LineEdit = main.get_node("MarginContainer/VBoxContainer/KeyContainer/ApiKeyInput")
	var message_input: LineEdit = main.get_node("MarginContainer/VBoxContainer/InputContainer/MessageInput")
	var chat_display: RichTextLabel = main.get_node("MarginContainer/VBoxContainer/ChatDisplay")
	var status_label: Label = main.get_node("MarginContainer/VBoxContainer/StatusLabel")

	_expect(model_input.text == "swe-2-flash", "model defaults to swe-2-flash (free SWE model)")

	# API-key persistence (works through either the SecurePasswordStore
	# extension or the user:// ConfigFile fallback).
	main._delete_persisted_api_key()
	main.api_key = "test-devin-key"
	_expect(main._persist_api_key(), "api key persists")
	_expect(main._load_persisted_api_key() == "test-devin-key", "persisted key reloads")
	_expect(main._has_persisted_api_key(), "has_persisted_api_key reports true")
	main._refresh_api_key_input()
	_expect(api_key_input.text == "", "saved key is not echoed back into the field")
	_expect("saved" in api_key_input.placeholder_text.to_lower(), "placeholder marks the saved key")
	main._delete_persisted_api_key()
	_expect(main._load_persisted_api_key() == "", "key gone after delete")

	# Sending without a key gets a friendly error and stays local.
	main.api_key = ""
	message_input.text = "hello"
	main._on_send_pressed()
	_expect(main.messages.is_empty(), "send blocked without an API key")
	_expect(not main.request_pending, "no request in flight without an API key")
	_expect("api key" in status_label.text.to_lower(), "status explains the missing key")

	# build_request_body shapes an OpenAI-compatible request.
	main.api_key = "test-devin-key"
	main.messages = [{"role": "user", "content": "hi"}]
	var parsed = JSON.parse_string(main.build_request_body())
	_expect(parsed is Dictionary, "request body is JSON")
	if parsed is Dictionary:
		_expect(parsed.get("model") == "swe-2-flash", "request body carries swe-2-flash")
		_expect(parsed.get("stream") == false, "request body disables streaming")
		var msgs = parsed.get("messages")
		_expect(
			msgs is Array and msgs.size() == 1 and msgs[0].get("content") == "hi",
			"request body carries the conversation"
		)

	# parse_response: success, API error, malformed body, empty choices.
	var ok = main.parse_response(200, '{"choices":[{"message":{"role":"assistant","content":"hi there"}}]}')
	_expect(ok.get("ok") == true and ok.get("reply") == "hi there", "200 response yields the reply")
	var unauthorized = main.parse_response(401, '{"error":{"message":"bad key"}}')
	_expect(
		unauthorized.get("ok") == false and "bad key" in unauthorized.get("error", ""),
		"401 surfaces the API error message"
	)
	_expect(main.parse_response(200, "not json").get("ok") == false, "malformed body reports an error")
	_expect(main.parse_response(200, '{"choices":[]}').get("ok") == false, "empty choices reports an error")

	# A completed response lands in the transcript (simulated, no network).
	main.messages = []
	main._on_request_completed(
		HTTPRequest.RESULT_SUCCESS, 200, PackedStringArray(),
		'{"choices":[{"message":{"content":"pong"}}]}'.to_utf8_buffer()
	)
	_expect(
		main.messages.size() == 1 and main.messages[0].get("role") == "assistant"
		and main.messages[0].get("content") == "pong",
		"completed response appends the assistant reply"
	)
	_expect("pong" in chat_display.text, "chat display shows the reply")

	# User text typed into the key field is adopted as the live key.
	main.api_key_input.text = "typed-key"
	main.api_key_input.text_changed.emit("typed-key")
	_expect(main.api_key == "typed-key", "typing a key updates the in-memory key")

	main.queue_free()
	await process_frame
