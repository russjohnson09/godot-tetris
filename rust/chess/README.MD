# Chess

A playable chess game — the standard rules on an 8x8 board —
built as a small Rust workspace. The rules state lives in a
display-independent core crate (`chess_core`); the ggez app
(`chess_app`) only renders that state and translates clicks/keys
into core API calls. This mirrors the layout used by
`rust/checkers`, `rust/mancala` and `rust/scrabble` (`core` + `app`).

## Layout

```
rust/chess/
├── Cargo.toml          workspace (core + app)
├── core/               chess_core — pure game logic, no dependencies
│   ├── src/game.rs       ChessGame, Move, full legal move generation, castling/en passant/promotion, draw detection, undo
│   ├── src/ai.rs         best_move — two-ply negamax AI (material + mate)
│   └── tests/game_tests.rs  17 tests over hand-built positions
└── app/                chess_app — ggez 0.10 front-end (binary: chess)
    ├── src/main.rs       app state machine (menu/playing/summary), click-to-select/move input, AI turns
    ├── src/layout.rs     board geometry and hit testing
    ├── src/sound.rs      synthesized step/capture knocks (as in checkers)
    └── src/render.rs     board, letter pieces (P/N/B/R/Q/K), highlights, check ring, menu and summary
```

Board coordinates are `(file, rank)` with files `0..8` = a..h and
ranks `0..8` top-to-bottom as seen from White's side (Black's back
rank is rank index 0 / "8", White's pawn row is index 6 / "2").
Algebraic square names follow (`(4, 6)` = `e2`).

## Rules implemented

- All piece movement; pawns move one square forward (two from the
  starting rank when both squares are empty), capture diagonally,
  and promote on the last rank. Promotion moves are generated for
  queen, rook, bishop and knight; the ggez app auto-queens (the
  core API takes any choice via `Move::promotion`).
- En passant is available only immediately after an enemy pawn
  double-step, and removes the passed pawn.
- Castling: king two squares toward a rook, rook swings next to
  the king; illegal out of, through, or into check, or with pieces
  between. Rights are lost when the king or rook moves or the
  rook is captured.
- A move leaving the mover's own king in check is illegal (pins
  are handled by filtering pseudo-legal moves).
- Win by checkmate; draw by stalemate, the fifty-move rule,
  insufficient material to mate (bare kings, king + minor, or
  same-colour bishops), or threefold repetition.

Background: <https://en.wikipedia.org/wiki/Chess>

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/chess/Cargo.toml            # whole workspace (core + app)
cargo run --manifest-path rust/chess/Cargo.toml -p chess_app
cargo test --manifest-path rust/chess/Cargo.toml -p chess_core
```

No assets or fonts are required: pieces are drawn as coloured
discs with their letter (P/N/B/R/Q/K), and sounds are synthesized
in memory. A screenshot can be regenerated with
`GGEZ_SCREENSHOT=$PWD/rust/chess/screenshots/chess.png` (the app
plays a few opening moves first); `build-scripts/capture-ggez-screenshots.sh`
includes Chess in the full run.

## How to play

| Action | Input |
|--------|-------|
| Start the game | `Enter` (in the menu) |
| Toggle White Human/AI | `1` (in the menu) |
| Toggle Black Human/AI | `2` (in the menu) |
| Move a piece | Click one of your pieces, then a highlighted square (gold dot = move, orange ring = capture) |
| New game (same settings) | `Space`, or `R` on the summary screen |
| Undo last move | `U` |
| Back to menu | `Esc` / `Q`, or `M` on the summary screen |
| Quit | `Esc` / `Q` in the menu |

The selected piece is ringed in gold and its legal destinations
are marked; a king in check gets a red ring, and castling is just
a king move of two squares. The status line shows the side to
move, any check, and the last move in coordinate notation
(`e2e4`, `e7e8q`, `e1g1` = castling). Promotions in this front-end
always choose a queen.

## Core API sketch

```rust
use chess_core::{ChessGame, Color, Move, best_move};

let mut game = ChessGame::new();                 // standard starting position
let moves = game.legal_moves_from(4, 6);         // e2 pawn
game.make_move(moves[0])?;                       // one move
let won = game.winner();                         // Some(color) on checkmate

if let Some(mv) = best_move(&game, game.current_player) {
    game.make_move(mv)?;                         // AI move
}
game.undo();                                     // restore the prior position

// Custom position (tests, puzzles, front-ends):
let game = ChessGame::from_position(&pieces, Color::White)
    .with_castling(rights)
    .with_en_passant(Some((3, 5)));
```

Illegal moves (wrong colour, off-piece, leaving the king in
check, moving after the game ends) fail with a `MoveError` and
leave the game untouched.

## AI

`chess_core::best_move` is a two-ply negamax search (own move plus
the opponent's reply) over the material balance — pawn 100,
knight 320, bishop 330, rook 500, queen 900 — with checkmate
scored as decisive. It takes free pieces, avoids hanging its own,
and always mates in one when it can, but it is not a chess engine:
there is no opening book, endgame tablebase, or deep search (the
same spirit as the AI in `rust/checkers` and `rust/scrabble`).
Returns `None` when the game is over or it is not that player's
turn.
