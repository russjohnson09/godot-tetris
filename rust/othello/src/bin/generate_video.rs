use othello_game::ai;
use othello_game::game::{Board, GameState};
use std::fs;
use othello_game::render_shared::render_frame_to_image;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all("assets")?;
    
    let mut board = Board::new();
    let mut frame_count = 0;
    let mut frame_paths: Vec<String> = Vec::new();
    
    println!("Simulating AI vs AI game and rendering review frames...");
    
    // Render initial board state frame
    let initial_frame = render_frame_to_image(&board, frame_count)?;
    let path = format!("assets/frame_{:04}.png", frame_count);
    initial_frame.save(&path)?;
    frame_paths.push(path);
    frame_count += 1;
    
    while board.state == GameState::Playing && frame_count < 200 {
        let player = board.current_player;
        if let Some((r, c)) = ai::Ai::get_best_move(&board, player) {
            board.make_move(r, c);
            
            let frame = render_frame_to_image(&board, frame_count)?;
            let path = format!("assets/frame_{:04}.png", frame_count);
            frame.save(&path)?;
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