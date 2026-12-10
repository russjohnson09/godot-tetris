# Secure Password Store GDExtension

Provides secure credential storage for Godot 4 apps across Windows, Android, and Linux.

- **Windows**: Windows Credential Manager
- **Android**: Android Keystore-encrypted SharedPreferences
- **Linux**: kernel keyutils keyring

## GDScript Usage

```gdscript
var vault = $SecurePasswordStore
vault.store_password("api_key", "sk-...")
if vault.has_password("api_key"):
    var key = vault.get_password("api_key")
vault.delete_password("api_key")
```
