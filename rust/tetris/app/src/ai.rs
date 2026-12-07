// ai.rs
use tetris_core::{Game, BOARD_WIDTH, BOARD_HEIGHT};

pub struct AI;

impl AI {
    /// Evaluate all possible placements for the current piece and perform the best move.
    pub fn make_move(game: &mut Game) {
        let mut best_score = f32::NEG_INFINITY;
        let mut best_action = None;

        // Try rotating and moving left/right/down to find the placement with the best board heuristic score
        let actions = [
            (0, 0),   // None / drop
            (-1, 0),  // Left
            (1, 0),   // Right
            (0, 1),   // Down
            (-2, 0),
            (2, 0),
        ];

        // Also try rotation
        let mut sim_rot = game.clone();
        sim_rot.rotate_clockwise();
        let score_rot = evaluate_board(&sim_rot);
        if score_rot > best_score {
            best_score = score_rot;
            best_action = Some(AIOp::Rotate);
        }

        for &(dx, dy) in &actions {
            let mut sim = game.clone();
            sim.move_by(dx, dy);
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

fn evaluate_board(game: &Game) -> f32 {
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
        for y in 0..BOARD_HEIGHT {
            if board_grid[y][x] {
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
    let score_weight = 1.0;
    let height_weight = -0.510066;
    let holes_weight = -0.35663;
    let bumpiness_weight = -0.184483;

    (game.score as f32 * score_weight)
        + (aggregate_height as f32 * height_weight)
        + (holes as f32 * holes_weight)
        + (bumpiness as f32 * bumpiness_weight)
}
