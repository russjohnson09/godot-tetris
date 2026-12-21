# Implementation Summary

## Overview
Added a new GitHub Actions workflow to build `godot/board_games` for Linux on every push to `main` as well as manually via `workflow_dispatch`.

## Changes Made
1. **New Workflow File (`.github/workflows/build-board-games-linux.yml`)**:
   - Triggers on: `push` to `main` and `workflow_dispatch`.
   - Environment: `ubuntu-latest`.
   - Installs Rust toolchain, sound and build dependencies (`libudev-dev`, `libasound2-dev`, `pkg-config`, `xvfb`).
   - Downloads and sets up non-mono Godot 4.8 stable editor and export templates.
   - Builds host GDExtensions (`checkers_godot` and `klondike_godot`) using Cargo.
   - Runs Godot with `xvfb-run` to import the project and export `godot/board_games` using the Linux preset (`BoardGamesLinux.zip`).
   - Uploads the resulting Linux debug export as a GitHub Actions artifact (`godot-board-games-linux-debug`).
