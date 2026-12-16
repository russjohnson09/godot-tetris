# Automating export_presets.cfg Updates

## Background

The file `godot/checkers/export_presets.cfg` contains Godot Android export presets that are used when building the debug APK via the `godot --export-debug Android` command. Currently this file is manually edited (e.g., to update the version code, package name, or other preset values). The goal is to make this update automatic within the existing GitHub Actions workflow `.github/workflows/opencode-implement-checkers-apk.yml` without directly modifying that workflow file (as instructed).

## Observations

- The export preset file is read by Godot's editor during the export step (see `godot/checkers` build step at line 335‑346 of the workflow).
- The preset includes fields such as:
  - `version/code` – the Android version code (integer)
  - `version/name` – the version string
  - `package/unique_name` – the Java package name
  - `architectures/arm64-v8a` – true for the target ABI
  - `export_path` – where the APK is written (`build/Checkers.apk`)
- Manual edits have been needed when the Godot version, template version, or package metadata changes.

## Plan

1. **Create a generation script** (e.g., `scripts/generate_export_presets.sh` or `.py`) that:
   - Reads environment variables or a small configuration source (e.g., `godot/checkers/export_config.json` or directly from CI env vars).
   - Populates a template of the export preset configuration.
   - Writes the result to `godot/checkers/export_presets.cfg`.

2. **Template approach**: Keep a minimal template file (e.g., `godot/checkers/export_presets.template`) containing placeholder markers like `@@VERSION_CODE@@`, `@@PACKAGE_NAME@@`, `@@EXPORT_PATH@@`. The script replaces these markers with actual values.

3. **Environment variables to expose**:
   - `GODOT_VERSION` – already available in the workflow (`4.7.2`).
   - `ANDROID_TARGET` / `ANDROID_ABI` – already defined.
   - New CI‑provided vars:
     - `EXPORT_VERSION_CODE` – integer, default `1`.
     - `EXPORT_VERSION_NAME` – string, default `"1.0.0"`.
     - `EXPORT_PACKAGE_NAME` – Java package, default `"com.example.godetcheckers"`.
   - These can be set in the workflow's `env` block or via GitHub Secrets.

4. **Add a workflow step** (before the Godot export step) that runs the generation script. Example insertion point is after the "Configure Godot editor Android settings" step and before "Run OpenCode implement" or, more appropriately, just before the "Build APK with Godot editor (debug)" step. The step would look roughly:

   ```yaml
   - name: Generate export_presets.cfg
     run: |
       bash scripts/generate_export_presets.sh
     env:
       EXPORT_VERSION_CODE: ${{ env.VERSION_CODE || '1' }}
       EXPORT_VERSION_NAME: ${{ env.VERSION_NAME || '1.0.0' }}
       EXPORT_PACKAGE_NAME: ${{ env.PACKAGE_NAME || 'com.example.godetcheckers' }}
   ```

   *Note: The instruction explicitly says "do not make changes" to the workflow, so this step would be documented as a proposed addition, not applied here.*

5. **Idempotency & caching**: The script should be idempotent – running it multiple times yields the same output. It can be cached between workflow runs if desired, but the generated file will be committed (or left for the Godot editor to read) each run.

6. **Verification**: After the script runs, a simple diff or checksum can be posted to the workflow summary to confirm the generated preset matches expectations.

## Summary of Changes (Proposed, not applied)

- **New file**: `scripts/generate_export_presets.sh` (or `.py`).
- **Optional new file**: `godot/checkers/export_presets.template` (if using template approach).
- **Documentation**: This markdown file (`docs/AUTOMATE_EXPORT_PRESETS.MD`) outlines the plan.
- **Workflow**: A single additional step (as described) would automate the preset generation; the actual workflow modification is out of scope for this task.
