# Secure Password Store Godot Demo

Minimal Godot project exercising the `SecurePasswordStore` GDExtension.

## Usage

```bash
cargo build --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml
godot-4 --headless --import --path godot_secure_password_store
godot-4 --headless --path godot_secure_password_store --quit-after 120
```
