# GitHub Actions Job 153758450760 Failure Analysis

**Job URL:** https://github.com/russjohnson09/godot-tetris/actions/runs/49892213336/job/153758450760  
**Run ID:** 49892213336  
**Job Name:** Build godot/bpm APK  
**Workflow:** opencode-implement (with godot APKs)  
**Branch:** feat/build-apk  
**Commit:** 37c1784d1b955829441f703fd851d65f5996a009  
**Date:** 2026-12-16T20:07:34Z  
**Runner:** ubuntu-26.04 (Mesa llvmpipe, no hardware Vulkan)

---

## Executive Summary

The job **failed at Step 15** ("Build APK with Godot editor (debug)") with exit code 1. The Android APK (Bpm.apk) was **successfully built and signed**, but the subsequent **Linux export failed** because the Linux export templates (`linux_debug.x86_64`, `linux_release.x86_64`) were not installed.

**Root cause:** The active workflow (`.github/workflows/opencode-implement.yml`) only extracts Android export templates. The `workflows/opencode-implement.yml` copy already contains the fix (extracting both Android and Linux templates).

---

## Step-by-Step Status

| Step | Name | Status | Conclusion |
|------|------|--------|------------|
| 1 | Set up job | completed | success |
| 2 | actions/checkout@v6 | completed | success |
| 3 | actions-rust-lang/setup-rust-toolchain@v2 | completed | success |
| 4 | Install sound | completed | success |
| 5 | Install Java 17 | completed | success |
| 6 | Install Godot editor and export templates | completed | success |
| 7 | Check godot version | completed | success |
| 8 | Add Android Rust target | completed | success |
| 9 | Install Android SDK | completed | success |
| 10 | Install NDK and cargo-ndk | completed | success |
| 11 | Configure Godot editor Android settings | completed | success |
| 12 | Build host extension (debug) | completed | skipped (no GDExtension) |
| 13 | Import project | completed | success |
| 14 | Build Android arm64 extension (debug) | completed | skipped (no GDExtension) |
| 15 | **Build APK with Godot editor (debug)** | **completed** | **failure** |
| 16–20 | Post-build steps | completed | skipped |

---

## Error Details (from full log)

### 1. Fatal Error: Linux Export Template Missing
```
ERROR: Cannot export project with preset "Linux" due to configuration errors:
No export template found at the expected path:
/home/runner/.local/share/godot/export_templates/4.8.stable/linux_debug.x86_64
No export template found at the expected path:
/home/runner/.local/share/godot/export_templates/4.8.stable/linux_release.x86_64
```
**Location:** Step 15, Linux export sub-step (`--export-debug Linux "build/BpmLinux.zip"`)
**Why:** The template installation step (line 260 in `.github` workflow) only extracts `android_*.apk` and `version.txt`. Linux templates (`linux_debug.x86_64`, `linux_release.x86_64`) are not copied to `$templates_dir/`.

### 2. Warning: No Project Icon
```
ERROR: No project icon specified. Please specify one in the Project Settings under Application -> Config -> Icon
```
**Location:** During Android export (`--export-debug Android`)
**Impact:** Non-fatal (export continued and APK was signed). The `godot/bpm` project lacks an application icon in `project.godot`.

### 3. Warning: Vulkan Surface Extension Missing
```
ERROR: Required Vulkan instance extension VK_KHR_surface not found.
   at: _initialize_instance_extensions (drivers/vulkan/rendering_context_driver_vulkan.cpp:494)
```
**Occurrences:** 3 (once per Godot invocation: import, Android export, Linux export)
**Why:** GitHub Actions ubuntu-26.04 runners use Mesa llvmpipe (software rasterizer) which lacks Vulkan surface support.
**Impact:** Non-fatal — Godot falls back to OpenGL 4.5 (Core Profile) and continues. All three invocations completed their primary tasks (import succeeded, Android export succeeded, Linux export failed for a different reason).

---

## Root Cause Analysis

### Workflow Template Installation Comparison

| File | Android Templates | Linux Templates |
|------|-------------------|-----------------|
| `.github/workflows/opencode-implement.yml` (ACTIVE) | ✅ Extracted | ❌ **Missing** |
| `workflows/opencode-implement.yml` (STAGED FIX) | ✅ Extracted | ✅ Extracted |

**Active workflow (`.github/`), lines 260–261:**
```bash
unzip -q "${tmp_dir}/templates.tpz" "templates/android_*.apk" "templates/version.txt" -d "${tmp_dir}/templates"
cp "${tmp_dir}"/templates/templates/android_*.apk "${tmp_dir}/templates/templates/version.txt" "$templates_dir/"
```

**Fixed workflow (`workflows/`), lines 258–268:**
```bash
unzip -q "${tmp_dir}/templates.tpz" \
  "templates/android_*.apk" \
  "templates/linux_debug.x86_64" \
  "templates/linux_release.x86_64" \
  "templates/version.txt" -d "${tmp_dir}/templates"
cp "${tmp_dir}"/templates/templates/android_*.apk "${tmp_dir}/templates/templates/version.txt" "$templates_dir/"
cp "${tmp_dir}"/templates/templates/linux_debug.x86_64 "${tmp_dir}/templates/templates/linux_release.x86_64" "$templates_dir/"
chmod +x "$templates_dir/linux_debug.x86_64" "$templates_dir/linux_release.x86_64"
test -f "$templates_dir/linux_debug.x86_64"
test -f "$templates_dir/linux_release.x86_64"
```

The fix was implemented in task 119 (per BOT_TASKS.MD) but only applied to the `workflows/` copy, not the active `.github/` workflow.

---

## Next Steps / Fix Plan

### Immediate Fix (Required)
**Copy the staged workflow to activate the fix:**
```bash
cp workflows/opencode-implement.yml .github/workflows/opencode-implement.yml
```
This will:
- Install both Android and Linux export templates
- Allow the Linux export step to succeed
- Unblock the matrix legs for all 4 Godot projects (checkers, othello, bpm, marbles)

### Additional Improvements (Optional, Non-Blocking)
1. **Add project icon for godot/bpm** — Set `application/config/icon` in `godot/bpm/project.godot` to eliminate the "No project icon" warning.
2. **Consider removing Linux export from matrix** — If Linux builds aren't needed, remove the `--export-debug Linux` step (lines 399–403) to avoid dependency on Linux templates and reduce build time.
3. **Vulkan warnings on CI** — The `VK_KHR_surface` errors are cosmetic on headless runners. No action needed unless Vulkan-specific features are required.

---

## Verification Checklist (Post-Fix)
After copying `workflows/opencode-implement.yml` to `.github/workflows/opencode-implement.yml` and pushing:

- [ ] All 4 matrix legs (checkers, othello, bpm, marbles) complete without "export template not found" errors
- [ ] Android APK artifacts are uploaded for each project
- [ ] Linux export ZIP artifacts are uploaded for each project
- [ ] Slack notifications include both APK and Linux ZIP for each project
- [ ] No regression in checkers/othello GDExtension builds

---

## Files Referenced
- **Full job log:** `docs/GITHUB_JOB_153758450760_LOGS.MD` (2313 lines, ANSI stripped)
- **Active workflow (broken):** `.github/workflows/opencode-implement.yml`
- **Staged fix:** `workflows/opencode-implement.yml`
- **Task tracking:** `BOT_TASKS.MD` (task 128)

---

*Generated as part of BOT_TASKS.MD task 128 execution.*