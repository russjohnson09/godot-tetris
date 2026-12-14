# racing

A simple top-down 2D racing game built with ggez (0.10) and `rust/racing/core`.

## Overview

- **Track**: oval elliptical circuit with a drawn road band, white edge
  lines and a chequered start/finish line (`docs/PUBLIC_DOMAIN_CAR_SOUNDS.MD`
  for the audio details). The road edge is a hard boundary: the car centre
  is clamped inside the road (with gravel-style drag while pressed against
  the edge), so you cannot drive across the grass
- **Player car**: arcade physics (throttle/brake/steer, drag, speed clamp),
  drawn as a top-down car (wheels, body, cabin, windshield) rotated to its
  heading
- **AI car**: follows the centreline easing up to a deliberately modest
  ~0.9 rad/s — much slower than a full-throttle player (~2.0–2.5 rad/s
  equivalent), so a careful player can win comfortably
- **Laps**: 3 laps to finish; race position (1st/2nd) and lap counter shown in HUD
- **Finish**: a centred banner shows `You Win!` / `You Lose!` with a try-again
  prompt (R anytime, Enter once finished), and a synthesized jingle plays —
  a rising C–E–G–C arpeggio on a win, a descending A–F–D–A phrase on a loss
  (generated sine melody in `app/src/audio.rs`, no extra assets)
- **Audio** (rodio, `app/src/audio.rs`): plays CC0 car sounds from `assets/sounds/` (Freesound preview MP3s; provenance in `assets/sounds/SOURCES.MD`)
  - engine loop (`engine_loop.mp3`, CC0 Freesound 369054 `car_idle_ext_loop.wav` by AndrewAlexander) — loops continuously while racing, pitch-shifted with speed via rodio `Player::set_speed`: 1.00× at idle (0 px/s) rising linearly to 2.50× at top speed (300 px/s), reverse clamped at 0.75× (examples in `docs/PUBLIC_DOMAIN_CAR_SOUNDS.MD`). It pauses the moment the race finishes (cutting any rev/skid still sounding) and resumes on restart
  - rev (`rev.mp3`, CC0 472610) — C key
  - skid (`skid.mp3`, CC0 637161) — auto-triggers on hard braking at speed (≥150 px/s)
  - horn (`horn.mp3`, CC0 371853) — Space key
  - finish jingles — synthesized by the `Melody` rodio `Source` in `audio.rs`
    (happy ascending arpeggio on a player win, sad descending phrase on a loss);
    played the moment the race finishes, right after the engine/rev stops

## Controls

These keys are also shown on screen in a panel in the top-left corner
(`draw_controls_help` in `app/src/main.rs`), so they can be discovered
in-game without opening this file:

| Key | Action |
|-----|--------|
| W / ↑ | Accelerate |
| S / ↓ | Brake / reverse |
| A / ← | Steer left |
| D / → | Steer right |
| C | Rev engine |
| Space | Horn |
| R | Restart race |
| Enter | Try again (once finished) |
| Esc | Quit |

## Running

```sh
cargo run --manifest-path rust/Cargo.toml -p racing_app
cargo test --manifest-path rust/Cargo.toml -p racing_core
```

## Workspace layout

- `rust/Cargo.toml` — workspace with `racing_core` and `racing_app` members
- `rust/racing/core/` — display-independent simulation (`racing_core`)
- `rust/racing/app/` — ggez front end (`racing_app`); embeds CC0 MP3s via `include_bytes!`
- `rust/racing/app/assets/sounds/SOURCES.MD` — provenance for the CC0 audio

Audio note: rodio's mp3 feature is enabled to decode the bundled preview MP3s.
If playback fails (no audio device), the game still runs — audio errors are
logged but not fatal.
