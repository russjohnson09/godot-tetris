# Godot UI Examples — desktop & mobile

Responsive UI patterns that work at any window size or aspect ratio,
for both desktop (mouse/keyboard) and mobile (touch). Open
`project.godot` in Godot 4.x and run the main scene (`main.tscn`),
then pick an example. Resize the window or rotate the device —
every example adapts.

**Display setup (in `project.godot`):**

- `window/stretch/mode="canvas_items"` + `window/stretch/aspect="expand"`:
  the UI keeps its layout sizes but reflows into the available space
  instead of letterboxing.
- `window/handheld/orientation="sensor"`: landscape or portrait.
- `pointing/emulate_touch_from_mouse` / `emulate_mouse_from_touch`:
  one input path for mouse and touch in the editor.

## The examples

| # | Scene | Demonstrates |
|---|---|---|
| 1 | `scenes/main_menu.tscn` | Full-screen menu: top/bottom bars anchored to the edges, centered content inside a `ScrollContainer`, big (≥64px) buttons, keyboard shortcuts (1–5, Esc) beside touch. |
| 2 | `scenes/settings.tscn` | Scrollable settings page: `HSlider`s with 48px grab height, 56px `CheckBox` toggles, an equal-width segmented button row (Low/Medium/High), live value labels, `F` toggles fullscreen. |
| 3 | `scenes/hud_demo.tscn` | In-game HUD overlay: corner-anchored clusters (score top-left, buttons top-right, lives/timer bottom-center), `mouse_filter = IGNORE` on the HUD root so taps reach the game while buttons still work, a dimming pause overlay (Esc/P or ❚❚). Tap anywhere to score. |
| 4 | `scenes/form_demo.tscn` | Sign-up form inside a vertical `ScrollContainer` + `CenterContainer`: 56px-tall fields, email keyboard type, `secret = true` passwords, inline validation, scrolls so the focused field clears the on-screen keyboard. |
| 5 | `scenes/dialog_demo.tscn` | `AcceptDialog` / `ConfirmationDialog` popups with `min_size` so they stay readable on phones, plus a text-input dialog (`LineEdit` child + `confirmed` signal). |

## Rules of thumb used throughout

1. **Anchor to edges, center the rest.** Roots are full-rect
   (`anchors_preset = 15`); bars pin to top/bottom
   (`anchor_* = 1.0` with fixed offsets); content sits in a
   `CenterContainer`.
2. **Scroll vertically, never horizontally.** Long content goes in a
   `ScrollContainer` with `horizontal_scroll_mode = 0` so portrait
   phones can still reach every control.
3. **Touch targets ≥ 48px** (we use 56–72px for buttons, sliders and
   checkboxes), with ≥ 8px separation.
4. **Fonts ≥ 18px** for body text, 24px+ on interactive controls.
5. **Mouse + touch + keyboard together:** every action has a tap
   target and a key shortcut (number keys, Esc, F, P, Enter), and
   focus is grabbed for controller/keyboard navigation.
6. **HUD corners stay corners.** At any aspect ratio the score,
   pause/sound buttons and lives/timer remain in their corners and
   never cover the center of the playfield.

## Trying it on mobile

Export with an Android preset (see `godot/checkers/Dockerfile` / the
`example_workflows/` Android examples for the toolchain) or run via
Godot's remote-debug to a device. The examples need no assets and no
GDExtension — pure GDScript scenes.
