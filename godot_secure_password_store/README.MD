# Secure Password Store Godot Demo

Minimal Godot project exercising the `SecurePasswordStore` GDExtension.

## Usage

```bash
cargo build --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml
godot-4 --headless --import --path godot_secure_password_store
godot-4 --headless --path godot_secure_password_store --quit-after 120
```

## Android

The extension initializes `ndk-context` itself on Android (Option A —
see
[`rust/secure_password_store/ANDROID_SETUP.MD`](../rust/secure_password_store/ANDROID_SETUP.MD)),
so no Java plugin or export-preset setup is needed: a stock Android
export works out of the box.

Build the final APK with the project's Dockerfile (cross-compiles the
extension, then exports with the Godot editor — no host-side
Godot/Rust/Android SDK required). Run from the repository root:

```bash
docker build -f godot_secure_password_store/Dockerfile \
  -t secure-password-store/android-apk .
docker run --rm -v "$PWD/out:/out" secure-password-store/android-apk
# -> ./out/Secure Password Store.apk
```

The APK is signed with a throwaway debug keystore generated inside the
image; supply a real release keystore before distributing a release
build (`--build-arg CARGO_PROFILE=release`).
