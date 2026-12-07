use othello_game::ai;
use othello_game::game::{Board, Cell, GameState};
use image::{Rgba, RgbaImage};
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all("assets")?;

    let mut board = Board::new();
    let mut frame_count = 0;
    let mut frame_paths: Vec<String> = Vec::new();

    let width = 800;
    let height = 600;
    
    println!("Simulating AI vs AI game and rendering review frames...");

    // Helper to draw a filled circle on RgbaImage
    fn draw_circle(img: &mut RgbaImage, cx: f32, cy: f32, radius: f32, color: Rgba<u8>) {
        let min_x = (cx - radius).floor().max(0.0) as u32;
        let max_x = (cx + radius).ceil().min(img.width() as f32 - 1.0) as u32;
        let min_y = (cy - radius).floor().max(0.0) as u32;
        let max_y = (cy + radius).ceil().min(img.height() as f32 - 1.0) as u32;

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                if dx * dx + dy * dy <= radius * radius {
                    img.put_pixel(x, y, color);
                }
            }
        }
    }

    // Render initial board state frame
    {
        let mut img = RgbaImage::new(width, height);
        for y in 0..height {
            for x in 0..width {
                img.put_pixel(x, y, Rgba([20, 90, 50, 255]));
            }
        }
        let board_size = 480.0f32;
        let start_x = (800.0 - board_size) / 2.0;
        let start_y = 60.0;
        let cell_size = board_size / 8.0;

        // Draw grid lines
        for i in 0..=8 {
            let pos = (i as f32 * cell_size) as u32;
            let sx = start_x as u32;
            let sy = start_y as u32;
            let bsz = board_size as u32;
            // Vertical line
            if sx + pos < width {
                for y in sy..(sy + bsz) {
                    img.put_pixel(sx + pos, y, Rgba([0, 0, 0, 255]));
                    if sx + pos + 1 < width {
                        img.put_pixel(sx + pos + 1, y, Rgba([0, 0, 0, 255]));
                    }
                }
            }
            // Horizontal line
            if sy + pos < height {
                for x in sx..(sx + bsz) {
                    img.put_pixel(x, sy + pos, Rgba([0, 0, 0, 255]));
                    if sy + pos + 1 < height {
                        img.put_pixel(x, sy + pos + 1, Rgba([0, 0, 0, 255]));
                    }
                }
            }
        }

        // Draw pieces
        for r in 0..8 {
            for c in 0..8 {
                let cx = start_x + c as f32 * cell_size + cell_size / 2.0;
                let cy = start_y + r as f32 * cell_size + cell_size / 2.0;
                match board.grid[r][c] {
                    Cell::Piece(othello_game::game::Player::Black) => {
                        draw_circle(&mut img, cx, cy, cell_size * 0.38, Rgba([30, 30, 30, 255]));
                    }
                    Cell::Piece(othello_game::game::Player::White) => {
                        draw_circle(&mut img, cx, cy, cell_size * 0.38, Rgba([230, 230, 220, 255]));
                    }
                    Cell::Empty => {}
                }
            }
        }

        let path = format!("assets/frame_{:04}.png", frame_count);
        img.save(&path)?;
        frame_paths.push(path);
        frame_count += 1;
    }
    
    while board.state == GameState::Playing && frame_count < 200 {
        let player = board.current_player;
        if let Some((r, c)) = ai::Ai::get_best_move(&board, player) {
            board.make_move(r, c);
            
            let mut img = RgbaImage::new(width, height);
            for y in 0..height {
                for x in 0..width {
                    img.put_pixel(x, y, Rgba([20, 90, 50, 255]));
                }
            }
            
            let board_size = 480.0f32;
            let start_x = (800.0 - board_size) / 2.0;
            let start_y = 60.0;
            let cell_size = board_size / 8.0;
            
            // Draw grid lines
            for i in 0..=8 {
                let pos = (i as f32 * cell_size) as u32;
                let sx = start_x as u32;
                let sy = start_y as u32;
                let bsz = board_size as u32;
                if sx + pos < width {
                    for y in sy..(sy + bsz) {
                        img.put_pixel(sx + pos, y, Rgba([0, 0, 0, 255]));
                        if sx + pos + 1 < width {
                            img.put_pixel(sx + pos + 1, y, Rgba([0, 0, 0, 255]));
                        }
                    }
                }
                if sy + pos < height {
                    for x in sx..(sx + bsz) {
                        img.put_pixel(x, sy + pos, Rgba([0, 0, 0, 255]));
                        if sy + pos + 1 < height {
                            img.put_pixel(x, sy + pos + 1, Rgba([0, 0, 0, 255]));
                        }
                    }
                }
            }

            // Draw pieces
            for row in 0..8 {
                for col in 0..8 {
                    let cx = start_x + col as f32 * cell_size + cell_size / 2.0;
                    let cy = start_y + row as f32 * cell_size + cell_size / 2.0;
                    match board.grid[row][col] {
                        Cell::Piece(othello_game::game::Player::Black) => {
                            draw_circle(&mut img, cx, cy, cell_size * 0.38, Rgba([30, 30, 30, 255]));
                        }
                        Cell::Piece(othello_game::game::Player::White) => {
                            draw_circle(&mut img, cx, cy, cell_size * 0.38, Rgba([230, 230, 220, 255]));
                        }
                        Cell::Empty => {}
                    }
                }
            }

            let path = format!("assets/frame_{:04}.png", frame_count);
            img.save(&path)?;
            frame_paths.push(path);
            frame_count += 1;
        } else {
            break;
        }
    }

    // Combine the saved frames into a video and delete the individual frames.
    combine_frames(&frame_paths)?;

    println!("Generated {} review frames and combined them into {}", frame_count, VIDEO_PATH);

    Ok(())
}

/// The path of the combined video output, saved under assets/.
const VIDEO_PATH: &str = "assets/review.gif";

/// Combines the saved frame images into an animated GIF video and deletes the individual frame images.
fn combine_frames(frame_paths: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if frame_paths.is_empty() {
        return Ok(());
    }

    // Load the saved frame images.
    let mut frames: Vec<image::Frame> = Vec::with_capacity(frame_paths.len());
    for path in frame_paths {
        let img = image::open(path)?.into_rgba8();
        let delay = image::Delay::from_numer_denom_ms(100, 1);
        frames.push(image::Frame::from_parts(img, 0, 0, delay));
    }

    // Combine the frames into a single animated GIF video.
    {
        let file = fs::File::create(VIDEO_PATH)?;
        let mut encoder = image::codecs::gif::GifEncoder::new(file);
        encoder.encode_frames(frames)?;
    }

    // Delete the individual frame images after the video is complete.
    for path in frame_paths {
        fs::remove_file(path)?;
    }

    Ok(())
}
