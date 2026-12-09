extends Control

@onready var chat_display: RichTextLabel = $VBoxContainer/ChatDisplay
@onready var message_input: LineEdit = $VBoxContainer/InputContainer/MessageInput
@onready var send_button: Button = $VBoxContainer/InputContainer/SendButton
@onready var provider_option: OptionButton = $VBoxContainer/TopContainer/ProviderOption
@onready var model_input: LineEdit = $VBoxContainer/TopContainer/ModelInput
@onready var api_key_input: LineEdit = $VBoxContainer/TopContainer/ApiKeyInput
@onready var save_key_button: Button = $VBoxContainer/TopContainer/SaveKeyButton
@onready var clear_key_button: Button = $VBoxContainer/TopContainer/ClearKeyButton
@onready var status_label: Label = $VBoxContainer/StatusLabel

var chat_core: Node = null

func _ready() -> void:
	if ClassDB.class_exists("OpenRouterChatCore"):
		chat_core = ClassDB.instantiate("OpenRouterChatCore")
		add_child(chat_core)
		print("OpenRouterChatCore instantiated successfully!")
	else:
		push_error("OpenRouterChatCore class not found!")
		status_label.text = "Error: OpenRouterChatCore extension not loaded."
		return

	provider_option.add_item("OpenRouter")
	provider_option.add_item("Google")
	provider_option.item_selected.connect(_on_provider_selected)

	model_input.text = "openrouter/free"
	chat_core.set_model(model_input.text)
	chat_core.set_provider("OpenRouter")

	var secure_storage_supported: bool = chat_core.secure_storage_supported()
	save_key_button.disabled = not secure_storage_supported
	clear_key_button.disabled = not secure_storage_supported

	send_button.pressed.connect(_on_send_pressed)
	message_input.text_submitted.connect(func(_text): _on_send_pressed())

	model_input.text_changed.connect(func(new_text):
		if chat_core:
			chat_core.set_model(new_text)
	)

	api_key_input.text_changed.connect(func(new_text):
		if chat_core:
			if _current_provider_name() == "OpenRouter":
				chat_core.set_openrouter_api_key(new_text)
			else:
				chat_core.set_google_api_key(new_text)
	)
	save_key_button.pressed.connect(_on_save_key_pressed)
	clear_key_button.pressed.connect(_on_clear_key_pressed)
	api_key_input.text_submitted.connect(func(_text): _on_save_key_pressed())

	_refresh_api_key_input()

func _current_provider_name() -> String:
	return provider_option.get_item_text(provider_option.get_selected())

## Loads the selected provider's securely stored key (if any) into the chat
## core and updates the API-key field to match, without ever displaying a
## stored key: a saved key is indicated by the placeholder text instead.
func _refresh_api_key_input() -> void:
	if not chat_core:
		return
	var provider_name = _current_provider_name()
	chat_core.load_api_key(provider_name)
	api_key_input.text = ""
	if chat_core.has_stored_api_key(provider_name):
		api_key_input.placeholder_text = "Key saved securely for %s — type to replace" % provider_name
	elif chat_core.secure_storage_supported():
		api_key_input.placeholder_text = "Enter API key, then Save Key"
	else:
		api_key_input.placeholder_text = "Secure storage unavailable on this platform"

func _on_save_key_pressed() -> void:
	if not chat_core:
		return
	# text_changed has already copied the typed key into the chat core.
	if chat_core.store_api_key(_current_provider_name()):
		_refresh_api_key_input()

func _on_clear_key_pressed() -> void:
	if not chat_core:
		return
	if chat_core.delete_api_key(_current_provider_name()):
		_refresh_api_key_input()

func _on_provider_selected(index: int) -> void:
	if not chat_core:
		return
	var provider_name = provider_option.get_item_text(index)
	chat_core.set_provider(provider_name)
	if provider_name == "OpenRouter":
		model_input.text = "openrouter/free"
		chat_core.set_model("openrouter/free")
	else:
		model_input.text = "gemini-flash-lite-latest"
		chat_core.set_model("gemini-flash-lite-latest")
	_refresh_api_key_input()

func _on_send_pressed() -> void:
	if not chat_core:
		return
	var text = message_input.text.strip_edges()
	if text.is_empty():
		return
	
	if chat_core.is_loading():
		return

	message_input.text = ""
	var success = chat_core.send_message(text)
	if not success:
		status_label.text = "Failed to send message (empty or busy)."

func _process(_delta: float) -> void:
	if not chat_core:
		return

	if chat_core.is_loading():
		status_label.text = "Status: Loading chat response..."
	else:
		var err = chat_core.get_last_error()
		if not err.is_empty():
			status_label.text = "Error: " + err
		else:
			status_label.text = "Status: Ready"

	update_chat_display()

var last_message_count: int = -1
func update_chat_display() -> void:
	if not chat_core:
		return
	var count = chat_core.get_message_count()
	if count != last_message_count:
		last_message_count = count
		var text = ""
		for i in range(count):
			var role = chat_core.get_message_role(i)
			var content = chat_core.get_message_content(i)
			text += "[b]%s[/b]: %s\n\n" % [role.capitalize(), content]
		chat_display.text = text
