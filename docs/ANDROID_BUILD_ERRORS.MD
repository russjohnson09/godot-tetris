# Android Build Errors

This document records known Android build failures and their workarounds, referenced from `build-scripts/README.MD`.

## Known Issues

| Error | Cause | Workaround |
|---|---|---|
| `Export template not found for android` | Snap/distro mono Godot build missing export templates | Use **official non-mono Godot** 4.7.2.stable (installed at `/usr/local/bin/godot` in Dockerfile). See Dockerfile line 35. |
| `sdkmanager` license not accepted | Android SDK licenses not pre-accepted | Pre-accept licenses in Dockerfile (`yes \| sdkmanager --licenses`) |
| `ndk;27.2.12479018` not found | NDK version mismatch | Pin `ANDROID_NDK_VERSION=27.2.12479018` in Dockerfile and CI |
| `aarch64-linux-android` target missing | Rust target not installed | Pre-install with `rustup target add aarch64-linux-android` in Dockerfile |
| `cargo-ndk` not installed | Missing cross-compilation tool | Install `cargo-ndk` in Dockerfile via `cargo install cargo-ndk --locked` |
| `JAVA_HOME` not set | JDK path missing | Set `JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64` in Dockerfile |

## Sync Policy

Dockerfile, `example_workflows/build-godot-openrouter-chat-android.yml`, and `.github/workflows/build-extensions.yml` must keep versions in sync:

- Godot 4.7.2
- JDK 17
- build-tools 35.0.1
- platform android-35
- NDK 27.2.12479018
- cargo-ndk (latest locked)

## References

- `build-scripts/Dockerfile`
- `example_workflows/build-godot-openrouter-chat-android.yml`
- `.github/workflows/build-extensions.yml`
