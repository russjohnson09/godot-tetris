# Review of Godot Dependencies in `.github/workflows/opencode-implement.yml`

This document summarizes the review of `.github/workflows/opencode-implement.yml` for missing dependencies and configuration required to successfully run Godot (import, test, and export projects like `godot_othello`, `godot-tetris`, and `godot_openrouter_chat`) during the OpenCode implementation workflow on Ubuntu runners.

---

## 1. Current State in `.github/workflows/opencode-implement.yml`

Currently, the workflow installs Godot via Snap and basic audio/udev development headers:
```yaml
      - name: Install sound
        run: |
          sudo apt update
          sudo apt install libudev-dev libasound2-dev pkg-config -y
      - name: Install godot
        run: sudo snap install godot-4
```

---

## 2. Identified Issues & Missing Dependencies

### A. Snap Package Limitations
- **Mono vs. Non-Mono**: `sudo snap install godot-4` installs the **Mono (.NET/C#)** edition (`godot-4.x.x.stable.mono`). The projects in this repository use GDScript and Rust GDExtension libraries, not C#.
- **Snap Confinement & Export Templates**: Snap confinement isolates configuration and export templates under `~/snap/godot-4/`, leading to common export errors such as *"No export template found at the expected path"*.
- **Recommended Alternative**: Download the official non-mono official Linux binary (`Godot_v<version>-stable_linux.x86_64.zip`) and unpack matching export templates into `~/.local/share/godot/export_templates/<version>.stable/`, as implemented in `example_workflows/build-godot-openrouter-chat-android.yml` and `build-scripts/Dockerfile`.

### B. Missing Runtime & Rendering Libraries
Even with `--headless`, the Godot editor binary depends on several system libraries that may be missing on a minimal `ubuntu-latest` GitHub Actions runner:
- **Rendering & GPU**: `libgl1`, `libegl1`, `libvulkan1`
- **Windowing, Fonts & DBus**: `libxkbcommon0`, `libfontconfig1`, `libdbus-1-3`
- **Audio & Input**: `libasound2` (or `libasound2t64`), `libpulse0`, `libudev1`
- **Fonts**: `fonts-dejavu-core`
- **Display Server (for GUI/non-headless execution)**: `xvfb`

### C. Android Export Dependencies (If Exporting Mobile APKs)
If the workflow or agent execution involves exporting Android APKs (as in `build-godot-openrouter-chat-android.yml`):
- **JDK 17**: Required by Android SDK tools and Godot Android export.
- **Android SDK / NDK**: `platform-tools`, `build-tools`, `platforms;android-35`, and NDK (`27.2.12479018`).
- **Cargo NDK**: `cargo-ndk` for cross-compiling GDExtension libraries to `aarch64-linux-android`.
- **Editor Settings & Keystore**: `editor_settings-4.7.tres` pointing to JDK and Android SDK paths, along with a valid debug keystore (`debug.keystore`).

---

## 3. Recommendations for `.github/workflows/opencode-implement.yml`

To ensure Godot runs reliably and avoids build/export failures during OpenCode runs, update the workflow setup steps to match the robust setup defined in `build-scripts/Dockerfile`:

1. **Install Runtime & Rendering Dependencies via Apt**:
   ```bash
   sudo apt-get update && sudo apt-get install -y --no-install-recommends \
       libxkbcommon0 libfontconfig1 libdbus-1-3 \
       libgl1 libegl1 libvulkan1 libasound2t64 libpulse0 libudev1 \
       fonts-dejavu-core xvfb libudev-dev libasound2-dev pkg-config
   ```

2. **Replace Snap Godot with Official Non-Mono Release & Export Templates**:
   Instead of `sudo snap install godot-4`, download the official Linux x86_64 binary and extract export templates to `~/.local/share/godot/export_templates/<version>.stable/`.

3. **Configure Android Environment (if Android builds are executed)**:
   Include steps for Java 17, Android SDK/NDK installation, `cargo-ndk`, and editor settings configuration.
