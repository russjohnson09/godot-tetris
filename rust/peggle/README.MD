# Peggle

A very simple Peggle-style physics puzzle game. Aim the launcher at
the top of the screen, shoot balls that bounce off pegs, and clear
all the orange pegs to advance to the next level.

## How to play

- **Move the mouse** to aim the launcher
- **Click** (or press Space) to shoot a ball
- The ball bounces off pegs with gravity affecting its flight
- **Clear all orange pegs** to complete the level
- You have **10 balls** per level (green pegs grant extra balls)

### Peg colours

| Colour | Points | Effect |
|--------|--------|--------|
| Blue | 10 | Normal peg |
| Orange | 10 | Must clear all to win the level |
| Green | 10 | Grants +1 ball when hit |
| Purple | 50 | Bonus peg worth 5× points |

### Scoring

- Each peg hit awards its point value
- Unused balls at level end award 100 points each as a bonus
- Score carries over between levels

## Run

Execute cargo commands from the repository root:

```bash
cargo run --manifest-path rust/peggle/Cargo.toml -p peggle_app
```

### Controls

| Input | Effect |
|-------|--------|
| Mouse move | Aim launcher |
| Click / Space | Shoot ball |
| `R` | Restart current level |
| `N` | Next level (after winning) |
| `Esc` / `Q` | Quit |

## Layout

```
rust/peggle/
├── Cargo.toml          workspace: peggle_core + peggle_app
├── core/               peggle_core: game rules, physics, levels
│   └── src/
│       ├── lib.rs      crate root
│       ├── peg.rs      peg colours, positions, hit state
│       ├── ball.rs     ball physics, gravity, peg collisions
│       ├── level.rs    level generation (grid, circle, diamond patterns)
│       └── game.rs     game state, shooting, scoring, win/loss
└── app/                peggle_app (ggez front-end)
    └── src/
        └── main.rs     input handling, rendering, HUD
```

## Test

```bash
cargo test --manifest-path rust/peggle/Cargo.toml -p peggle_core
cargo test --manifest-path rust/peggle/Cargo.toml -p peggle_app
```

The core tests cover ball physics (gravity, wall bounces, peg
collision reflection), peg scoring, level generation, and game state
transitions — all without graphics hardware.
