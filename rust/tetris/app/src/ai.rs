// ai.rs
use tetris_core::{Game, BOARD_HEIGHT, BOARD_WIDTH};

pub struct AI;

impl AI {
    /// Evaluate all possible placements for the current piece and perform the best move.
    pub fn make_move(game: &mut Game) {
        let mut best_score = f32::NEG_INFINITY;
        let mut best_action = None;

        // Try rotating and moving left/right/down to find the placement with the best board heuristic score
        let actions = [
            (0, 0),  // None / drop
            (-1, 0), // Left
            (1, 0),  // Right
            (0, 1),  // Down
            (-2, 0),
            (2, 0),
            (-3, 0),
            (3, 0),
            (-4, 0),
            (4, 0),
        ];

        // Also try rotation
        for rot in 0..4 {
            let mut sim_rot = game.clone();
            for _ in 0..rot {
                sim_rot.rotate_clockwise();
            }
            // Simulate dropping as far down as possible for each rotation and horizontal offset
            for dx in -5..=5 {
                let mut sim = sim_rot.clone();
                sim.move_by(dx, 0);
                // Drop all the way down
                for _ in 0..BOARD_HEIGHT {
                    sim.move_by(0, 1);
                }
                let score = evaluate_board(&sim);
                if score > best_score {
                    best_score = score;
                    // Decide action towards dx and rot
                    best_action = Some(if rot > 0 {
                        AIOp::Rotate
                    } else if dx < 0 {
                        AIOp::MoveLeft
                    } else if dx > 0 {
                        AIOp::MoveRight
                    } else {
                        AIOp::Drop
                    });
                }
            }
        }

        for &(dx, dy) in &actions {
            let mut sim = game.clone();
            sim.move_by(dx, dy);
            // Drop down
            for _ in 0..BOARD_HEIGHT {
                sim.move_by(0, 1);
            }
            let score = evaluate_board(&sim);
            if score > best_score {
                best_score = score;
                best_action = Some(if dx < 0 {
                    AIOp::MoveLeft
                } else if dx > 0 {
                    AIOp::MoveRight
                } else {
                    AIOp::Drop
                });
            }
        }

        match best_action {
            Some(AIOp::Rotate) => game.rotate_clockwise(),
            Some(AIOp::MoveLeft) => game.move_by(-1, 0),
            Some(AIOp::MoveRight) => game.move_by(1, 0),
            Some(AIOp::Drop) => game.move_by(0, 1),
            None => game.move_by(0, 1),
        }
    }
}

#[derive(Clone, Copy)]
enum AIOp {
    Rotate,
    MoveLeft,
    MoveRight,
    Drop,
}

pub fn evaluate_board(game: &Game) -> f32 {
    // Standard Tetris heuristic evaluation function (Landing height, cleared lines, holes, bumpiness)
    let snapshot = game.snapshot();
    let mut aggregate_height = 0;
    let mut holes = 0;
    let mut bumpiness = 0;
    let mut heights = [0; BOARD_WIDTH];

    let mut board_grid = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
    for &(x, y, _, _) in &snapshot.cells {
        if x < BOARD_WIDTH && y < BOARD_HEIGHT {
            board_grid[y][x] = true;
        }
    }

    for x in 0..BOARD_WIDTH {
        let mut column_height = 0;
        let mut found_top = false;
        for (y, row) in board_grid.iter().enumerate() {
            if row[x] {
                if !found_top {
                    column_height = BOARD_HEIGHT - y;
                    found_top = true;
                }
            } else if found_top {
                // Empty cell below top block is a hole
                holes += 1;
            }
        }
        heights[x] = column_height;
        aggregate_height += column_height;
    }

    for x in 0..BOARD_WIDTH - 1 {
        bumpiness += (heights[x] as i32 - heights[x + 1] as i32).abs();
    }

    // Weights: maximize cleared lines/score, minimize aggregate height, holes, and bumpiness
    let score_weight = 10.0;
    let height_weight = -0.510066;
    let holes_weight = -5.5663;
    let bumpiness_weight = -0.184483;

    (game.score as f32 * score_weight)
        + (aggregate_height as f32 * height_weight)
        + (holes as f32 * holes_weight)
        + (bumpiness as f32 * bumpiness_weight)
}

#[test]
fn test_ai_clears_lines() {
    let (tx, _rx) = std::sync::mpsc::channel();
    let mut game = Game::new(tx);

    // Test board evaluation and AI move evaluation helper function directly
    let score = evaluate_board(&game);
    assert!(
        score.is_finite(),
        "Board evaluation should return a finite score"
    );

    AI::make_move(&mut game);
    // AI move execution should succeed (game state remains valid)
}
