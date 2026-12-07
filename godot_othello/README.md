# godot_othello

A minimal Godot project placeholder for the OTHello extension that lives under `rust/othello`.

## Project layout

- `project.godot` — Godot project settings (main scene: `res://main.tscn`)
- `main.tscn` — A simple scene with a root `Node2D`

## How to run

1. Open the `godot_othello` folder as a project in Godot 4.7.2 (or later) via the Project Manager.
2. Press **Play** (F5) to run the main scene.
3. The project currently has no user code; it will later be wired to the OTHello extension under `rust/othello`.

To build/export with the extension, see the instructions in the `rust/othello` directory.

You can also launch the project from the command line:

```bat
"C:\Godot_v4.7.2-stable_win64\Godot_v4.7.2-stable_win64.exe" --path "C:\dev\godot-tetris\godot_othello" --headless --quit
```
