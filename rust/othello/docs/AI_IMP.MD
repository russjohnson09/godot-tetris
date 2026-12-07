# AI Implementation Documentation

## Overview
The AI for this Othello implementation is designed to provide responsive and tactical gameplay for single-player mode. It is located in `src/ai.rs` and currently utilizes a greedy heuristic approach that evaluates available moves based on immediate gains.

## Current Implementation Details (`src/ai.rs`)
1. **Move Generation:** 
   - The AI retrieves all valid moves for the current player using `board.get_valid_moves(player)`.
   - If no valid moves are available, it returns `None` (prompting a pass).
2. **Heuristic Evaluation:**
   - For each valid move, the AI calculates how many opponent pieces would be flipped using `board.get_flipped_pieces(row, col, player)`.
   - It selects the move that maximizes the number of flipped pieces (`max_flipped`), serving as a simple yet effective greedy heuristic for early/mid-game piece capture.

## Future Enhancements & Algorithmic Roadmap
To elevate the AI from greedy move-selection to strategic search, the following components can be integrated:
- **Positional Weight Matrix:** Giving higher priority to stable squares like corners (`(0,0)`, `(7,0)`, `(0,7)`, `(7,7)`) and penalizing dangerous squares near corners (X-squares and C-squares).
- **Minimax with Alpha-Beta Pruning:** Simulating multiple turns ahead to anticipate opponent responses and prune sub-optimal branches.
- **Mobility Evaluation:** Maximizing our available moves while minimizing the opponent's available legal moves.
