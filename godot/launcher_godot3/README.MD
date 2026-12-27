# Game Launcher (Godot 3)

An XMB-style boot menu for the Raspberry Pi 3B — modeled on the
RetroArch / PlayStation 3 cross media bar. A horizontal band of
categories sits across the screen; the focused category drops a
vertical list of items under its icon. It is a new Godot 3.6 / GLES2
project because the Pi 3's VideoCore IV GPU only exposes OpenGL ES 2.0
(see `docs/technical/deploy_targets/raspberry_pi/RASPBERRY_PI_3.MD`).

The lists are populated with mock items — the repo's own games, a
RetroArch core list, media placeholders, settings entries, and power
actions. "Launching" shows an overlay naming the item; no command is
run yet.

## Controls

| Input | Action |
| --- | --- |
| D-pad / left stick Left–Right, or arrow keys | Switch category |
| D-pad / left stick Up–Down, or arrow keys | Select item in the focused category |
| A button, Enter, or Space | "Launch" the selected item (mock overlay) |
| B button or Esc | Close the overlay, or quit |

Navigation uses the built-in `ui_left`/`ui_right`/`ui_up`/`ui_down`/
`ui_accept`/`ui_cancel` actions; `project.godot` re-declares them with
the default keyboard + d-pad bindings plus left-analog-stick axes.
Each category remembers its selected row.

## Running

```sh
./run.sh          # launches on $DISPLAY, or under Xvfb as a fallback
GODOT3=/path/to/Godot_v3.6 ./run.sh
```

`GODOT3` defaults to the arm64 binary path used on the Pi
(`~/.local/opt/godot3/Godot_v3.6-stable_linux.arm64`). The project has
no importable assets (fonts load directly), so no import pass is
needed.

## Testing

```sh
./test.sh
```

Runs `tests/test_runner.tscn` under Xvfb: loads the real scene,
exercises keyboard / `InputEventAction` / joypad-button navigation,
clamping, per-category selection memory, and the launch overlay, and
exits 0/1. `tests/syntax_check.gd` (`godot3 -s`) is a parse-only smoke
check. `tools/capture_screenshots.tscn` (run under Xvfb like the test)
writes PNGs of the menu to `screenshots/` for visual review.

## Layout

- `main.tscn` / `main.gd` — XMB band, item columns, highlight, clock,
  help line, launch overlay; mock data lives in `main.gd` `categories`.
- `category_tab.tscn` / `menu_item.tscn` / `item_column.tscn` —
  instanced per category / item.
- `xmb_icon.gd` — `tool` script that draws the flat geometric glyphs
  (gamepad, disc, play, note, sliders, power, info) with canvas
  primitives; no image assets.
- `fonts/*.tres` + `theme.tres` — DynamicFont sizes on the Lato faces
  copied from `godot/board_games` (OFL; see `assets/fonts/README.md`).

Window: 480×320, `2d`/`expand` stretch, `low_processor_mode` — sized
for the Pi 3 like `godot/tripeaks_godot3`.
