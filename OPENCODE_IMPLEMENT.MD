# Implementation Summary

## Overview
Fixed the failing `Build Godot Board Games for Linux` GitHub workflow (`godot board games Linux build`): it was missing the Spider Solitaire GDExtension build step, so Godot could not load `SpiderGodot.gdextension` (which references `res://../../rust/spider_godot/target/debug/libspider_godot.so`), causing the import/export to fail with the missing spider solitaire extension.

## Changes Made
1. **Workflow Fix (`.github/workflows/build-board-games-linux.yml`)**:
   - The "Build GDExtensions" step previously built only `checkers_godot` (`rust/checkers/checkers_godot`) and `klondike_godot` (`rust/klondike/klondike_godot`).
   - Added the missing `spider_godot` GDExtension build: `cargo build --manifest-path rust/spider_godot/Cargo.toml -p spider_godot`, producing `rust/spider_godot/target/debug/libspider_godot.so` that `SpiderGodot.gdextension` expects (`linux.debug.x86_64` / `linux.release.x86_64` paths).
   - Renamed the step to "Build GDExtensions (checkers_godot, klondike_godot, and spider_godot)".
   - Verified locally that the `spider_godot` crate compiles cleanly with its path dependency `spider_solitaire_core` (`rust/spider_solitaire/core`) and the `godot = "0.2"` bindings, producing the shared library at the exact path the `.gdextension` file expects.

## Verification
- `cargo build --manifest-path rust/spider_godot/Cargo.toml -p spider_godot` succeeds; `rust/spider_godot/target/debug/libspider_godot.so` (80 MB debug build) is produced at the path referenced by `SpiderGodot.gdextension`.
- With the extension library present, the workflow's subsequent `--import` and `--export-debug Linux` steps will no longer fail on the missing Spider Solitaire extension.

## Commit
- `8f39caf` on branch `winbuild`: "Fix Linux board games build: add missing spider_godot GDExtension build step" (2 insertions, 1 deletion in `.github/workflows/build-board-games-linux.yml`).
