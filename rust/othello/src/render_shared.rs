// Shared rendering logic for othello board, grid lines, and pieces.
// This module provides rendering functions that can be used by both
// the ggez-based main application and the video generation utility.

use crate::game::{Board, Cell, Player};
use ggez::graphics::{Canvas, Color, DrawParam, Image, Mesh};
use ggez::{Context, GameResult};

/// Board rendering parameters - extracted from main.rs for sharing.
pub const BOARD_SIZE: f32 = 480.0;
pub const WINDOW_WIDTH: f32 = 800.0;
pub const WINDOW_HEIGHT: f32 = 600.0;
pub const START_X: f32 = (WINDOW_WIDTH - BOARD_SIZE) / 2.0;
pub const START_Y: f32 = 60.0;
pub const CELL_SIZE: f32 = BOARD_SIZE / 8.0;

/// Draw the board background image onto a ggez Canvas.
pub fn draw_board_image(canvas: &mut Canvas, board_image: &Image) {
    canvas.draw(
        board_image,
        DrawParam::default()
            .dest(ggez::glam::Vec2::new(START_X, START_Y))
            .scale(ggez::glam::Vec2::new(
                BOARD_SIZE / board_image.width() as f32,
                BOARD_SIZE / board_image.height() as f32,
            )),
    );
}

/// Draw grid lines onto a ggez Canvas.
pub fn draw_grid_lines(ctx: &mut Context, canvas: &mut Canvas) -> GameResult {
    for i in 0..=8 {
        let pos = i as f32 * CELL_SIZE;
        // Vertical
        let v_line = Mesh::new_line(
            ctx,
            &[
                ggez::glam::Vec2::new(START_X + pos, START_Y),
                ggez::glam::Vec2::new(START_X + pos, START_Y + BOARD_SIZE),
            ],
            1.5,
            Color::BLACK,
        )?;
        canvas.draw(&v_line, DrawParam::default());

        // Horizontal
        let h_line = Mesh::new_line(
            ctx,
            &[
                ggez::glam::Vec2::new(START_X, START_Y + pos),
                ggez::glam::Vec2::new(START_X + BOARD_SIZE, START_Y + pos),
            ],
            1.5,
            Color::BLACK,
        )?;
        canvas.draw(&h_line, DrawParam::default());
    }
    Ok(())
}

/// Draw pieces onto a ggez Canvas using the provided piece images.
pub fn draw_pieces(canvas: &mut Canvas, board: &Board, black_image: &Image, white_image: &Image) {
    for (r, row) in board.grid.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            let cx = START_X + c as f32 * CELL_SIZE + CELL_SIZE / 2.0;
            let cy = START_Y + r as f32 * CELL_SIZE + CELL_SIZE / 2.0;

            match cell {
                Cell::Piece(Player::Black) => {
                    let size = CELL_SIZE * 0.8;
                    canvas.draw(
                        black_image,
                        DrawParam::default()
                            .dest(ggez::glam::Vec2::new(cx, cy))
                            .offset(ggez::glam::Vec2::new(0.5, 0.5))
                            .scale(ggez::glam::Vec2::new(
                                size / black_image.width() as f32,
                                size / black_image.height() as f32,
                            )),
                    );
                }
                Cell::Piece(Player::White) => {
                    let size = CELL_SIZE * 0.8;
                    canvas.draw(
                        white_image,
                        DrawParam::default()
                            .dest(ggez::glam::Vec2::new(cx, cy))
                            .offset(ggez::glam::Vec2::new(0.5, 0.5))
                            .scale(ggez::glam::Vec2::new(
                                size / white_image.width() as f32,
                                size / white_image.height() as f32,
                            )),
                    );
                }
                Cell::Empty => {}
            }
        }
    }
}

/// Render a complete frame to an image buffer using the `image` crate.
/// This function is used by generate_video.rs to produce frames that
/// match the visual appearance of the main game (using actual PNG assets).
pub fn render_frame_to_image(
    board: &Board,
    _frame_count: usize,
) -> Result<image::RgbaImage, Box<dyn std::error::Error>> {
    // Load assets from disk
    let board_img = image::open("assets/board.png")?.into_rgba8();
    let black_img = image::open("assets/black_piece.png")?.into_rgba8();
    let white_img = image::open("assets/white_piece.png")?.into_rgba8();

    let width = WINDOW_WIDTH as u32;
    let height = WINDOW_HEIGHT as u32;
    let mut frame = image::RgbaImage::new(width, height);

    // Fill background
    for y in 0..height {
        for x in 0..width {
            frame.put_pixel(x, y, image::Rgba([20, 90, 50, 255]));
        }
    }

    // Draw board image scaled to BOARD_SIZE
    let board_w = BOARD_SIZE as u32;
    let board_h = BOARD_SIZE as u32;
    let scaled_board = image::imageops::resize(
        &board_img,
        board_w,
        board_h,
        image::imageops::FilterType::Triangle,
    );

    // Blit scaled board onto frame at START_X, START_Y
    let sx = START_X as u32;
    let sy = START_Y as u32;
    for y in 0..board_h {
        for x in 0..board_w {
            if sx + x < width && sy + y < height {
                frame.put_pixel(sx + x, sy + y, *scaled_board.get_pixel(x, y));
            }
        }
    }

    // Draw grid lines
    for i in 0..=8 {
        let pos = (i as f32 * CELL_SIZE) as u32;
        // Vertical line
        if sx + pos < width {
            for y in sy..(sy + board_h) {
                if y < height {
                    frame.put_pixel(sx + pos, y, image::Rgba([0, 0, 0, 255]));
                    if sx + pos + 1 < width {
                        frame.put_pixel(sx + pos + 1, y, image::Rgba([0, 0, 0, 255]));
                    }
                }
            }
        }
        // Horizontal line
        if sy + pos < height {
            for x in sx..(sx + board_w) {
                if x < width {
                    frame.put_pixel(x, sy + pos, image::Rgba([0, 0, 0, 255]));
                    if sy + pos + 1 < height {
                        frame.put_pixel(x, sy + pos + 1, image::Rgba([0, 0, 0, 255]));
                    }
                }
            }
        }
    }

    // Draw pieces
    let piece_size = (CELL_SIZE * 0.8) as u32;
    let scaled_black = image::imageops::resize(
        &black_img,
        piece_size,
        piece_size,
        image::imageops::FilterType::Triangle,
    );
    let scaled_white = image::imageops::resize(
        &white_img,
        piece_size,
        piece_size,
        image::imageops::FilterType::Triangle,
    );

    for (r, row) in board.grid.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            let cx = START_X + c as f32 * CELL_SIZE + CELL_SIZE / 2.0;
            let cy = START_Y + r as f32 * CELL_SIZE + CELL_SIZE / 2.0;

            match cell {
                Cell::Piece(Player::Black) => {
                    let dst_x = (cx - piece_size as f32 / 2.0).round() as i32;
                    let dst_y = (cy - piece_size as f32 / 2.0).round() as i32;
                    // Blit piece
                    for py in 0..piece_size {
                        for px in 0..piece_size {
                            let fx = dst_x + px as i32;
                            let fy = dst_y + py as i32;
                            if fx >= 0 && fx < width as i32 && fy >= 0 && fy < height as i32 {
                                let pixel = scaled_black.get_pixel(px, py);
                                if pixel[3] > 0 {
                                    // Only draw non-transparent pixels
                                    frame.put_pixel(fx as u32, fy as u32, *pixel);
                                }
                            }
                        }
                    }
                }
                Cell::Piece(Player::White) => {
                    let dst_x = (cx - piece_size as f32 / 2.0).round() as i32;
                    let dst_y = (cy - piece_size as f32 / 2.0).round() as i32;
                    // Blit piece
                    for py in 0..piece_size {
                        for px in 0..piece_size {
                            let fx = dst_x + px as i32;
                            let fy = dst_y + py as i32;
                            if fx >= 0 && fx < width as i32 && fy >= 0 && fy < height as i32 {
                                let pixel = scaled_white.get_pixel(px, py);
                                if pixel[3] > 0 {
                                    frame.put_pixel(fx as u32, fy as u32, *pixel);
                                }
                            }
                        }
                    }
                }
                Cell::Empty => {}
            }
        }
    }

    // Draw status text on the frame using a simple 5x7 bitmap font.
    // This provides UI text in video frames without external font dependencies.
    draw_status_text(&mut frame, board)?;

    Ok(frame)
}

/// Simple 5x7 bitmap font for ASCII characters needed in status text.
/// Each character is 5 pixels wide x 7 pixels high.
/// Returns an array of 5 bytes (one per column), where bit 0 = top pixel.
fn font_bitmap(ch: char) -> [u8; 5] {
    match ch {
        ' ' => [0, 0, 0, 0, 0],
        '!' => [0x02, 0x02, 0x02, 0x00, 0x02],
        '(' => [0x08, 0x14, 0x22, 0x00, 0x00],
        ')' => [0x22, 0x14, 0x08, 0x00, 0x00],
        ',' => [0x00, 0x00, 0x00, 0x02, 0x04],
        '-' => [0x00, 0x00, 0x1F, 0x00, 0x00],
        ':' => [0x00, 0x08, 0x00, 0x08, 0x00],
        '|' => [0x1F, 0x1F, 0x1F, 0x1F, 0x1F],
        '0' => [0x1F, 0x11, 0x11, 0x11, 0x1F],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x1F],
        '2' => [0x1F, 0x01, 0x1F, 0x10, 0x1F],
        '3' => [0x1F, 0x01, 0x0F, 0x01, 0x1F],
        '4' => [0x11, 0x11, 0x1F, 0x01, 0x01],
        '5' => [0x1F, 0x10, 0x1F, 0x01, 0x1F],
        '6' => [0x0F, 0x10, 0x1F, 0x11, 0x0F],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08],
        '8' => [0x0F, 0x11, 0x0F, 0x11, 0x0F],
        '9' => [0x1F, 0x11, 0x1F, 0x01, 0x1F],
        'A' => [0x1F, 0x11, 0x1F, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x1E, 0x11, 0x1E],
        'C' => [0x0F, 0x10, 0x10, 0x10, 0x0F],
        'D' => [0x1E, 0x11, 0x11, 0x11, 0x1E],
        'E' => [0x1F, 0x10, 0x1F, 0x10, 0x1F],
        'G' => [0x0F, 0x10, 0x17, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x1F, 0x11, 0x11],
        'I' => [0x1F, 0x04, 0x04, 0x04, 0x1F],
        'K' => [0x11, 0x12, 0x1C, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x1E, 0x10, 0x10],
        'R' => [0x1E, 0x11, 0x1E, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x0E, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x15, 0x15, 0x0A],
        'X' => [0x11, 0x0A, 0x04, 0x0A, 0x11],
        'Y' => [0x11, 0x0A, 0x04, 0x04, 0x04],
        'a' => [0x00, 0x0E, 0x01, 0x11, 0x0F],
        'c' => [0x00, 0x0E, 0x10, 0x10, 0x0E],
        'd' => [0x01, 0x01, 0x0D, 0x13, 0x0D],
        'e' => [0x00, 0x0E, 0x11, 0x1F, 0x10],
        'h' => [0x10, 0x10, 0x1E, 0x11, 0x11],
        'i' => [0x04, 0x00, 0x0C, 0x04, 0x0E],
        'k' => [0x10, 0x12, 0x1C, 0x12, 0x11],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x0E],
        'm' => [0x00, 0x1A, 0x15, 0x15, 0x11],
        'n' => [0x00, 0x1C, 0x12, 0x12, 0x12],
        'o' => [0x00, 0x0E, 0x11, 0x11, 0x0E],
        'r' => [0x00, 0x1C, 0x10, 0x10, 0x10],
        's' => [0x00, 0x0E, 0x10, 0x0E, 0x01],
        't' => [0x08, 0x1C, 0x08, 0x08, 0x06],
        'u' => [0x00, 0x11, 0x11, 0x11, 0x0E],
        'v' => [0x00, 0x11, 0x11, 0x0A, 0x04],
        'w' => [0x00, 0x11, 0x15, 0x15, 0x0A],
        _ => [0, 0, 0, 0, 0],
    }
}

/// Draw a single character using the 5x7 bitmap font.
fn draw_char(frame: &mut image::RgbaImage, x: u32, y: u32, ch: char, color: image::Rgba<u8>) {
    let bitmap = font_bitmap(ch);
    let width = frame.width() as i32;
    let height = frame.height() as i32;

    for col in 0..5u32 {
        let col_bits = bitmap[col as usize];
        for row in 0..7 {
            if col_bits & (1 << (6 - row)) != 0 {
                let fx = x as i32 + col as i32;
                let fy = y as i32 + row;
                if fx >= 0 && fx < width && fy >= 0 && fy < height {
                    frame.put_pixel(fx as u32, fy as u32, color);
                }
            }
        }
    }
}

/// Draw a string using the 5x7 bitmap font.
fn draw_text(frame: &mut image::RgbaImage, x: u32, y: u32, text: &str, color: image::Rgba<u8>) {
    let mut cursor_x = x;
    for ch in text.chars() {
        draw_char(frame, cursor_x, y, ch, color);
        cursor_x += 6; // 5 pixels wide + 1 pixel spacing
    }
}

/// Draw the status text matching main.rs UI.
fn draw_status_text(
    frame: &mut image::RgbaImage,
    board: &Board,
) -> Result<(), Box<dyn std::error::Error>> {
    let (black_score, white_score) = board.count_pieces();
    let white_text_color = image::Rgba([255, 255, 255, 255]);

    let status_text = match board.state {
        crate::game::GameState::Playing => {
            let player_str = match board.current_player {
                crate::game::Player::Black => "Black",
                crate::game::Player::White => "White",
            };
            format!(
                "Turn: {} | Black: {}  White: {} | [R]andom Move, [Reset]",
                player_str, black_score, white_score
            )
        }
        crate::game::GameState::GameOver { winner } => {
            let result = match winner {
                Some(crate::game::Player::Black) => "Game Over! Black Wins!",
                Some(crate::game::Player::White) => "Game Over! White Wins!",
                None => "Game Over! It's a Draw!",
            };
            format!(
                "{} (B: {} - W: {}) | [Reset]",
                result, black_score, white_score
            )
        }
    };

    // Draw at top of screen (y=15 matches main.rs)
    draw_text(frame, 160, 15, &status_text, white_text_color);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::GameState;

    /// Plays a full AI-vs-AI game to completion and saves the resulting
    /// game over screen image under `assets/game_over.png`.
    #[test]
    fn test_output_game_over_screen() {
        // Ensure the sprite assets exist for `render_frame_to_image`.
        crate::asset_gen::generate_assets();
        crate::asset_gen::generate_sounds();

        // Play out an AI-vs-AI game until it reaches the game over state.
        let mut board = Board::new();
        let mut guard = 0;
        while board.state == GameState::Playing && guard < 200 {
            let player = board.current_player;
            match crate::ai::Ai::get_best_move(&board, player) {
                Some((r, c)) => {
                    board.make_move(r, c);
                }
                None => break,
            }
            guard += 1;
        }

        // The game must actually be over for this test to be valid.
        assert!(
            matches!(board.state, GameState::GameOver { .. }),
            "game did not reach the game over state"
        );

        // Render the final board (game over screen) and save it to assets/.
        let frame = render_frame_to_image(&board, 0).expect("failed to render game over frame");
        frame
            .save("assets/game_over.png")
            .expect("failed to save game over screen image");
    }
}
