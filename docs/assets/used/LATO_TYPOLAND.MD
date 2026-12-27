# Lato — Used Assets

Lato sans-serif UI font, first adopted for `godot/board_games` and later
copied verbatim into `godot/launcher_godot3` (the Godot 3 XMB boot
launcher for the Raspberry Pi 3B).

## Provenance

| | |
|---|---|
| Font | Lato — Regular (400) and Bold (700) weights |
| Author | tyPoland (Łukasz Dziedzic) — <https://www.latofonts.com> |
| License | **SIL Open Font License 1.1** — free for commercial and personal use; bundling, embedding, and redistribution with software allowed provided the license text ships alongside |
| Source | <https://github.com/google/fonts/tree/main/ofl/lato> (`Lato-Regular.ttf`, `Lato-Bold.ttf`) |
| License text | `OFL.txt` next to each `.ttf` copy (also at <https://openfontlicense.org>) |
| Date verified | 2025-12-19 (board_games adoption); 2026-12-27 (launcher copies re-verified byte-identical) |

Upstream's own wording on commercial use: "The fonts can be used
without any limitations for commercial and non-commercial purposes"
(<https://www.latofonts.com/download/>).

## What was adopted

| Repo file | Used by | Notes |
|---|---|---|
| `godot/board_games/assets/fonts/Lato-Regular.ttf` | `godot/board_games/ui_theme.tres` (project custom theme) | default UI/body font |
| `godot/board_games/assets/fonts/Lato-Bold.ttf` | `godot/board_games/ui_theme.tres` | headings |
| `godot/launcher_godot3/assets/fonts/Lato-Regular.ttf` | `fonts/font_body.tres` (14px), `fonts/font_small.tres` (11px) via `theme.tres` and per-node `custom_fonts/font` | item rows, help line, clock, breadcrumb |
| `godot/launcher_godot3/assets/fonts/Lato-Bold.ttf` | `fonts/font_cat.tres` (13px), `fonts/font_title.tres` (20px) | category labels, launcher title |
| `godot/board_games/assets/fonts/OFL.txt`, `godot/launcher_godot3/assets/fonts/OFL.txt` | — | license text shipped beside the binaries, as the OFL requires |

The other upstream weights/styles (Hairline, Light, Semibold, Black,
Heavy and the italics — the family ships 18 files) were not adopted;
two weights cover the launcher's heading/body split.

## Modifications

None. All files are byte-identical to the google/fonts downloads —
the launcher's copies verify md5-identical to the board_games files.

## License checklist

- [x] Source URLs resolve to the original files.
- [x] License confirmed: SIL OFL 1.1 (per `OFL.txt` in the font's
      repo directory and <https://scripts.sil.org/OFL>) — commercial
      use, embedding, and redistribution bundled with software are all
      permitted.
- [x] Author recorded (tyPoland / Łukasz Dziedzic).
- [x] OFL restrictions noted and met: the font may not be sold by
      itself (we ship it inside a game project), and the Reserved Font
      Name "Lato" may not be reused by derivative *font* works (we
      ship the files unmodified, so no derivative exists).
- [x] `OFL.txt` kept alongside every redistributed copy.
- [x] No modifications made.
