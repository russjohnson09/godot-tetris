extends Node

func _ready() -> void:
	var vault = $SecurePasswordStore
	vault.stored.connect(func(entry): print("signal stored: ", entry))
	vault.deleted.connect(func(entry): print("signal deleted: ", entry))

	print("is_supported: ", vault.is_supported())
	
	if vault.is_supported():
		var stored = vault.store_password("api_key", "sk-secret-12345")
		print("store_password: ", stored)
		print("has_password: ", vault.has_password("api_key"))
		var pw = vault.get_password("api_key")
		print("get_password matches: ", pw == "sk-secret-12345")
		
		var deleted = vault.delete_password("api_key")
		print("delete_password: ", deleted)
		print("has_password after delete: ", vault.has_password("api_key"))
	else:
		print("Secure storage not supported on this platform/environment")

	print("Last error: ", vault.get_last_error())
	$DebugLabel.text = "is_supported: " + str(vault.is_supported()) + "\nlast_error: " + vault.get_last_error()