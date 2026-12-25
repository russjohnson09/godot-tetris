Welcome to the godot-tetris wiki!

This is a monorepo of small games and tools: Godot 4 projects under
`godot/` and over 45 independent Rust workspaces under `rust/`. Most games
follow a core + front-end split — a display-independent Rust `core`
crate owns the rules and state, and a ggez app, Godot GDExtension,
egui GUI, or terminal UI renders it.

## Rust documentation

- [Rust overview](Rust-Overview) — workspace layout, the core +
  front-end pattern, toolchain and lints
- [Rust project index](Rust-Project-Index) — every project under
  `rust/` and what it does
- [Rust Godot extensions](Rust-Godot-Extensions) — the `*_godot`
  GDExtension crates and how Godot projects load them
- [Rust build & test](Rust-Build-And-Test) — cargo commands, clippy,
  CI checks, and disk-usage notes

## Other pages

- [Roadmap](Roadmap)

## Maintainer notes

Solo play one player against AI for chess, checkers, klondike, and spider solitaire.

For asset sharing godot doesn't allow anything outside their main directory but rust does so default the assets to there.

klondike seed card draw.

1 draw vs 3 draw

https://www.pishop.us/product/game-hat-for-raspberry-pi/
