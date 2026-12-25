# Technology & AI Research for Othello

## Overview
For the Othello (Reversi) game implemented in Rust, incorporating an Artificial Intelligence (AI) opponent provides engaging single-player gameplay. Below is an evaluation of potential AI libraries and algorithms suitable for this project.

## AI Libraries in Rust

### 1. `ai-othello`
- **Description:** An Othello rules, evaluation, and alpha-beta search engine implemented in Rust with bitboards and complete pass handling.
- **Features:** 
  - Phase-aware evaluation and alpha-beta search.
  - Exact endgame solver.
  - Built-in strength presets (`beginner`, `easy`, `medium`, `hard`, `expert`, `maximum`).
- **Pros:** Specifically built for Othello, highly optimized, robust heuristics, and provides ready-to-use search configurations.
- **Cons:** Uses its own internal bitboard `Position` type, which would require mapping between our custom `Board` representation or using its rules directly.

### 2. `minimax` (from `minimax-rs`)
- **Description:** A generic implementation of Negamax and Alpha-Beta pruning in Rust.
- **Features:** 
  - Generic interfaces for two-player, perfect-knowledge games.
  - Single- and multi-threaded strategies with alpha-beta pruning, iterative deepening, and transposition tables.
- **Pros:** Highly flexible; allows implementing custom game rules and board evaluations without bringing in a locked-in game board representation.
- **Cons:** Requires writing custom game wrappers and evaluation functions.

### 3. `rust_reversi_core`
- **Description:** A Rust library for the game of Reversi including board management, legal move validation, multiple AI player implementations (random, piece evaluator, matrix evaluator), and alpha-beta search.
- **Pros:** Includes ready-made AI evaluation strategies (matrix weights, mobility, piece counts) and alpha-beta pruning.
- **Cons:** Heavy dependency if we already have our own custom game loop and board engine (`src/game.rs`).

## Recommended Approach
Since our project already contains a clean, working custom board implementation (`src/game.rs`), we can implement a custom Minimax AI with Alpha-Beta pruning directly or use a lightweight heuristic-based strategy. 

For standard Othello AI:
- **Heuristics:** 
  - **Piece Count:** Simple difference between player and opponent pieces (mostly useful in the very end).
  - **Mobility:** Number of valid moves available (more mobility is generally better).
  - **Corner Stability:** Corners (`(0,0)`, `(7,0)`, `(0,7)`, `(7,7)`) are stable pieces that can never be flipped.
  - **Positional Weights:** Predefined 8x8 weight matrix favoring corners, edge positions, and penalizing squares adjacent to corners (X-squares and C-squares).
- **Search Algorithm:** Minimax with Alpha-Beta Pruning at a fixed depth (e.g., depth 4–6).
